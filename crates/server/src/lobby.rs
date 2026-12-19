//! Which arenas in a region are running and how full they are. Arenas report in; joins ask for a seat.

use crate::query;
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;
use worker::*;

/// People in an arena before new arrivals start another, leaving room for friends with a link.
const COMFY: u32 = 8;
const FULL: u32 = 10;
/// Arenas report at least every minute; one that hasn't for this long is gone.
const STALE_MS: f64 = 150_000.0;

#[derive(Clone, Default, Serialize, Deserialize)]
struct Seats {
    people: u32,
    seen: f64,
}

#[durable_object]
pub struct Lobby {
    state: State,
    arenas: RefCell<Option<BTreeMap<String, Seats>>>,
}

impl DurableObject for Lobby {
    fn new(state: State, _env: Env) -> Self {
        Self { state, arenas: RefCell::new(None) }
    }

    async fn fetch(&self, req: Request) -> Result<Response> {
        let url = req.url()?;
        if self.arenas.borrow().is_none() {
            let saved = self.state.storage().get("arenas").await?.unwrap_or_default();
            self.arenas.borrow_mut().get_or_insert(saved);
        }
        let now = Date::now().as_millis() as f64;
        let reply = {
            let mut guard = self.arenas.borrow_mut();
            let arenas = guard.get_or_insert_default();
            arenas.retain(|_, s| now - s.seen < STALE_MS);
            match url.path() {
                "/report" => {
                    let id = query(&url, "id").unwrap_or_default();
                    let people = query(&url, "people").and_then(|n| n.parse().ok()).unwrap_or(0);
                    if people == 0 {
                        arenas.remove(&id);
                    } else {
                        arenas.insert(id, Seats { people, seen: now });
                    }
                    String::new()
                }
                _ => {
                    let full = query(&url, "full").unwrap_or_default();
                    if let Some(s) = arenas.get_mut(&full) {
                        s.people = FULL;
                    }
                    let wish = query(&url, "wish").filter(|w| arenas.get(w).is_some_and(|s| s.people < FULL));
                    let best = || arenas.iter().filter(|(_, s)| s.people < COMFY).max_by_key(|(_, s)| s.people);
                    let id = match wish.or_else(|| best().map(|(id, _)| id.clone())) {
                        Some(id) => id,
                        None => format!("{}-{}", query(&url, "region").unwrap_or_default(), code()),
                    };
                    let seats = arenas.entry(id.clone()).or_default();
                    seats.people += 1;
                    seats.seen = now;
                    id
                }
            }
        };
        let snapshot = self.arenas.borrow().clone();
        self.state.storage().put("arenas", snapshot.unwrap_or_default()).await?;
        Response::ok(reply)
    }
}

/// Four letters, without the ones that get misread.
fn code() -> String {
    const LETTERS: &[u8] = b"abcdefghjkmnpqrstuvwxyz";
    (0..4).map(|_| LETTERS[(js_sys::Math::random() * LETTERS.len() as f64) as usize] as char).collect()
}
