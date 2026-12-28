//! Which arenas in a region are running and how full they are. Arenas report in; joins ask for a seat.

use crate::guard::PER_ADDRESS;
use crate::sockets::Homes;
use crate::{ADDRESS, query};
use futures_util::future::{Either, join_all, select};
use serde::{Deserialize, Serialize};
use snowblower_sim::arena::OPENING_SECONDS;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::pin::pin;
use std::time::Duration;
use worker::*;

/// People in an arena before new arrivals start another, leaving room for friends with a link.
const COMFY: u32 = 8;
const FULL: u32 = 10;
/// Arenas report at least every minute; one that hasn't for this long is gone.
const STALE_MS: f64 = 150_000.0;

/// How long an arena gets to say who's in it before a join goes ahead without it.
const PATIENCE: Duration = Duration::from_secs(1);

#[derive(Clone, Default, Serialize, Deserialize)]
struct Seats {
    people: u32,
    seen: f64,
    /// Only a newly opened beginner arena can seat another beginner from the start.
    #[serde(default)]
    opening_until: Option<f64>,
    /// Sockets by address. Never stored: a lobby that has restarted or been asleep asks again.
    #[serde(skip)]
    homes: Homes,
    /// Whether `homes` has been asked for.
    #[serde(skip)]
    asked: bool,
    /// Whether `homes` is what the arena itself said, give or take seats promised since.
    #[serde(skip)]
    told: bool,
}

/// Someone who wants a seat.
#[derive(Default)]
struct Ask {
    region: String,
    opening: bool,
    /// The arena they'd like.
    wish: Option<String>,
    /// They were in it, so it may be holding their seat.
    back: bool,
    /// The one that just turned them away.
    full: Option<String>,
    /// Their address.
    home: Option<String>,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(transparent)]
struct Board(BTreeMap<String, Seats>);

impl Board {
    fn expire(&mut self, now: f64) {
        self.0.retain(|_, s| now - s.seen < STALE_MS);
    }

    fn report(&mut self, id: String, people: u32, homes: Homes, now: f64) {
        if people == 0 {
            self.0.remove(&id);
        } else {
            let opening_until = self.0.get(&id).and_then(|s| s.opening_until);
            self.0.insert(id, Seats { people, seen: now, opening_until, homes, asked: true, told: true });
        }
    }

    /// Arenas nobody has asked about addresses yet. Each comes up once, so a rush of joins after a
    /// restart doesn't ask them all over and over.
    fn unasked(&mut self) -> Vec<String> {
        let new = |(id, s): (&String, &mut Seats)| (!std::mem::replace(&mut s.asked, true)).then(|| id.clone());
        self.0.iter_mut().filter_map(new).collect()
    }

    /// Adds an arena's answer to any seats promised since it was asked, unless it has reported meanwhile.
    fn learn(&mut self, id: &str, homes: Homes) {
        if let Some(s) = self.0.get_mut(id)
            && !std::mem::replace(&mut s.told, true)
        {
            for (home, n) in homes {
                *s.homes.entry(home).or_default() += n;
            }
        }
    }

    fn held(&self, home: &str) -> u32 {
        self.0.values().filter_map(|s| s.homes.get(home)).sum()
    }

    /// The arenas an address is in, if it has all the sockets it may.
    fn crowded(&self, home: &str) -> Vec<String> {
        let within = |(id, s): (&String, &Seats)| s.homes.contains_key(home).then(|| id.clone());
        if self.held(home) < PER_ADDRESS { Vec::new() } else { self.0.iter().filter_map(within).collect() }
    }

    /// Replaces how many sockets an address was thought to have in an arena.
    fn correct(&mut self, id: &str, home: &str, homes: &Homes) {
        if let Some(s) = self.0.get_mut(id) {
            s.homes.insert(home.into(), homes.get(home).copied().unwrap_or(0));
        }
    }

    /// The arena to try, or nothing if the address has all the sockets it may.
    fn pick(&mut self, ask: &Ask, now: f64, code: impl Fn() -> String) -> Option<String> {
        if let Some(s) = ask.full.as_ref().and_then(|id| self.0.get_mut(id)) {
            s.people = FULL;
            // It was counted there when it was sent.
            if let Some(n) = ask.home.as_ref().and_then(|h| s.homes.get_mut(h)) {
                *n = n.saturating_sub(1);
            }
        }
        if ask.home.as_ref().is_some_and(|h| self.held(h) >= PER_ADDRESS) {
            return None;
        }
        // An arena counts the seats it holds, so to someone coming back a full one isn't. Only it can tell,
        // and it's always the first to be asked: once anywhere has said no, theirs has.
        let back = ask.back && ask.full.is_none();
        let wish = ask.wish.clone().filter(|w| self.0.get(w).is_some_and(|s| back || s.people < FULL));
        let held = back && wish.is_some();
        // A late start at zero points makes a first win unlikely even against gentle bots.
        // Invitations and reconnects still take precedence.
        let best = || {
            self.0
                .iter()
                .filter(|(_, s)| s.people < COMFY && (!ask.opening || s.opening_until.is_some_and(|t| now < t)))
                .max_by_key(|(_, s)| s.people)
        };
        let id =
            wish.or_else(|| best().map(|(id, _)| id.clone())).unwrap_or_else(|| format!("{}-{}", ask.region, code()));
        let seats = self.0.entry(id.clone()).or_insert_with(|| Seats {
            asked: true,
            opening_until: ask.opening.then_some(now + OPENING_SECONDS as f64 * 1000.0),
            ..Seats::default()
        });
        seats.people += !held as u32;
        seats.seen = now;
        if let Some(home) = &ask.home {
            *seats.homes.entry(home.clone()).or_default() += 1;
        }
        Some(id)
    }
}

#[durable_object(fetch)]
pub struct Lobby {
    state: State,
    env: Env,
    board: RefCell<Option<Board>>,
}

impl DurableObject for Lobby {
    fn new(state: State, env: Env) -> Self {
        Self { state, env, board: RefCell::new(None) }
    }

    /// `/report?id=&people=`, with sockets by address as the body, or `/pick?region=&wish=&back=&full=`, with
    /// the address in a header: URLs end up in logs.
    async fn fetch(&self, mut req: Request) -> Result<Response> {
        let url = req.url()?;
        if self.board.borrow().is_none() {
            let saved = self.state.storage().get("arenas").await?.unwrap_or_default();
            self.board.borrow_mut().get_or_insert(saved);
        }
        let now = || Date::now().as_millis() as f64;
        let id = if url.path() == "/report" {
            let homes = req.json().await.unwrap_or_default();
            let people = query(&url, "people").and_then(|n| n.parse().ok()).unwrap_or(0);
            self.with(|b| {
                b.expire(now());
                b.report(query(&url, "id").unwrap_or_default(), people, homes, now());
            });
            None
        } else {
            let ask = Ask {
                region: query(&url, "region").unwrap_or_default(),
                wish: query(&url, "wish"),
                opening: query(&url, "opening").as_deref() == Some("1"),
                back: query(&url, "back").as_deref() == Some("1"),
                full: query(&url, "full"),
                home: req.headers().get(ADDRESS)?,
            };
            self.with(|b| b.expire(now()));
            let new = self.with(Board::unasked);
            self.ask(new, None, Board::learn).await;
            if let Some(home) = &ask.home {
                let crowded = self.with(|b| b.crowded(home));
                self.ask(crowded, Some(home), |b, id, homes| b.correct(id, home, &homes)).await;
            }
            let id = self.with(|b| b.pick(&ask, now(), code));
            if id.is_none() {
                return Response::error("Too many from one address", 429);
            }
            id
        };
        let snapshot = self.with(|b| b.clone());
        self.state.storage().put("arenas", snapshot).await?;
        Response::ok(id.unwrap_or_default())
    }
}

impl Lobby {
    fn with<T>(&self, f: impl FnOnce(&mut Board) -> T) -> T {
        f(self.board.borrow_mut().get_or_insert_default())
    }

    /// Asks arenas who's in them. With an address, they first let go of its sockets that have gone quiet.
    /// An arena that doesn't answer is left as it was until it next reports.
    async fn ask(&self, ids: Vec<String>, clear: Option<&str>, then: impl Fn(&mut Board, &str, Homes)) {
        let then = &then;
        join_all(ids.iter().map(|id| async move {
            let answer = pin!(homes(&self.env, id, clear));
            if let Either::Left((Ok(homes), _)) = select(answer, Delay::from(PATIENCE)).await {
                self.with(|b| then(b, id, homes));
            }
        }))
        .await;
    }
}

async fn homes(env: &Env, id: &str, clear: Option<&str>) -> Result<Homes> {
    let headers = Headers::new();
    if let Some(home) = clear {
        headers.set(ADDRESS, home)?;
    }
    let mut init = RequestInit::new();
    init.with_headers(headers);
    let arena = env.durable_object("ARENA")?.get_by_name(id)?;
    arena.fetch_with_request(Request::new_with_init("https://arena/homes", &init)?).await?.json().await
}

/// Four letters, without the ones that get misread.
fn code() -> String {
    const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyz";
    (0..4).map(|_| LETTERS[(js_sys::Math::random() * LETTERS.len() as f64) as usize] as char).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;

    fn ask(home: &str) -> Ask {
        Ask { region: "wnam".into(), home: Some(home.into()), ..Ask::default() }
    }

    fn codes() -> impl Fn() -> String {
        let n = Cell::new(0);
        move || {
            n.set(n.get() + 1);
            format!("{:04}", n.get())
        }
    }

    #[test]
    fn beginners_get_a_fresh_start_unless_they_follow_a_link() {
        let (mut b, code) = (Board::default(), codes());
        let old = b.pick(&ask("a"), 0.0, &code).unwrap();
        let new = Ask { opening: true, ..ask("b") };
        let first = b.pick(&new, 100.0, &code).unwrap();
        assert_ne!(first, old);
        b.report(first.clone(), 1, Homes::new(), 4000.0);
        assert_eq!(b.pick(&new, 4500.0, &code), Some(first.clone()));
        assert_ne!(b.pick(&new, 5200.0, &code), Some(first));
        let invite = Ask { wish: Some(old.clone()), ..new };
        assert_eq!(b.pick(&invite, 5500.0, &code), Some(old));
    }

    #[test]
    fn an_address_gets_so_many_seats_and_no_more() {
        let (mut b, code) = (Board::default(), codes());
        for i in 0..PER_ADDRESS {
            assert!(b.pick(&ask("a"), 0.0, &code).is_some(), "seat {i}");
        }
        assert!(b.pick(&ask("a"), 0.0, &code).is_none());
        // A link to a game doesn't get around it, and nobody else is affected.
        let wish = b.0.keys().next_back().cloned();
        assert!(b.pick(&Ask { wish, ..ask("a") }, 0.0, &code).is_none());
        assert!(b.pick(&ask("b"), 0.0, &code).is_some());
        // Someone leaves, so someone can come.
        let (id, people) = b.0.iter().map(|(id, s)| (id.clone(), s.people)).next().unwrap();
        b.report(id, people, Homes::from([("a".into(), 1)]), 0.0);
        assert!(b.pick(&ask("a"), 0.0, &code).is_some());
    }

    #[test]
    fn a_full_arena_does_not_use_up_a_seat() {
        let (mut b, code) = (Board::default(), codes());
        let id = b.pick(&ask("a"), 0.0, &code).unwrap();
        let next = b.pick(&Ask { full: Some(id.clone()), ..ask("a") }, 0.0, &code).unwrap();
        assert_ne!(id, next);
        assert_eq!(b.held("a"), 1);
    }

    #[test]
    fn someone_coming_back_is_sent_to_the_game_holding_their_seat() {
        let (mut b, code) = (Board::default(), codes());
        b.report("wnam-aaaa".into(), FULL, Homes::new(), 0.0);
        let wish = Some("wnam-aaaa".to_string());
        // A full game of friends drops, and all of them come back before it next reports.
        for i in 0..FULL {
            let back = Ask { wish: wish.clone(), back: true, ..ask("a") };
            assert_eq!(b.pick(&back, 0.0, &code), wish, "friend {i}");
        }
        assert_eq!(b.0["wnam-aaaa"].people, FULL);
        // It's still full to anyone new, and to someone it isn't holding a seat for.
        assert_ne!(b.pick(&Ask { wish: wish.clone(), ..ask("b") }, 0.0, &code), wish);
        let refused = Ask { wish: wish.clone(), back: true, full: wish.clone(), ..ask("b") };
        let other = b.pick(&refused, 0.0, &code);
        assert_ne!(other, wish);
        let refused_again = Ask { full: other, ..refused };
        assert_ne!(b.pick(&refused_again, 0.0, &code), wish);
    }

    #[test]
    fn addresses_are_never_stored_and_are_asked_for_again() {
        let (mut b, code) = (Board::default(), codes());
        let id = b.pick(&ask("203.0.113.7"), 0.0, &code).unwrap();
        let saved = serde_json::to_string(&b).unwrap();
        assert!(!saved.contains("203.0.113.7") && !saved.contains("homes"), "{saved}");

        let mut b: Board = serde_json::from_str(&saved).unwrap();
        assert_eq!(b.unasked(), [id.clone()]);
        assert!(b.unasked().is_empty(), "asked twice");
        // Someone may be given a seat before the answer comes.
        b.pick(&ask("203.0.113.7"), 0.0, &code).unwrap();
        b.learn(&id, Homes::from([("203.0.113.7".into(), PER_ADDRESS - 1)]));
        assert!(b.pick(&ask("203.0.113.7"), 0.0, &code).is_none());
        // An answer that comes after a report says nothing new.
        b.report(id.clone(), 1, Homes::from([("203.0.113.7".into(), 1)]), 0.0);
        b.learn(&id, Homes::from([("203.0.113.7".into(), 1)]));
        assert_eq!(b.held("203.0.113.7"), 1);
    }

    #[test]
    fn a_house_whose_line_dropped_gets_back_in() {
        let (mut b, code) = (Board::default(), codes());
        while b.pick(&ask("a"), 0.0, &code).is_some() {}
        let arenas = b.crowded("a");
        assert_eq!(arenas.len(), b.0.len());
        assert!(b.crowded("b").is_empty());
        // The arenas have let go of the sockets nobody is behind.
        for id in &arenas {
            b.correct(id, "a", &Homes::new());
        }
        assert!(b.crowded("a").is_empty());
        assert!(b.pick(&ask("a"), 0.0, &code).is_some());
    }
}
