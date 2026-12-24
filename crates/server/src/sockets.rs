//! The sockets in a game, and which player each one is.

use crate::guard::Allowance;
use serde::{Deserialize, Serialize};
use snowblower_sim::arena::ConnId;
use snowblower_sim::config::TICK_HZ;
use std::collections::BTreeMap;

/// Ticks of silence before a socket may have nobody behind it.
const QUIET: u32 = 5 * TICK_HZ;

/// Sockets by address.
pub type Homes = BTreeMap<String, u32>;

/// Kept on the socket itself, which can outlive this object's memory. Numbers start over after a restart,
/// so a pass also says which start it's from: an old socket must never pass for a new player.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Pass {
    start: String,
    pub id: ConnId,
}

pub struct Socket<W> {
    pub id: ConnId,
    pub ws: W,
    /// The address it came from. Only ever in memory.
    home: String,
    pub allowance: Allowance,
    /// Ticks since it said anything. A client that's being played says something every tick.
    quiet: u32,
    /// Told to go, but still connected until the other end agrees. It has no seat, but it counts.
    pub closed: bool,
}

pub struct Sockets<W> {
    start: String,
    next: ConnId,
    list: Vec<Socket<W>>,
    /// Whether any came or went since `news` was last called.
    changed: bool,
}

impl<W> Sockets<W> {
    /// `start` must be different every time.
    pub fn new(start: String) -> Self {
        Self { start, next: 0, list: Vec::new(), changed: false }
    }

    pub fn next_pass(&mut self) -> Pass {
        let id = self.next;
        self.next += 1;
        Pass { start: self.start.clone(), id }
    }

    pub fn add(&mut self, pass: &Pass, ws: W, home: String) {
        self.list.push(Socket { id: pass.id, ws, home, allowance: Allowance::default(), quiet: 0, closed: false });
        self.changed = true;
    }

    /// The socket a pass belongs to, if it's from this start.
    pub fn find(&mut self, pass: Option<&Pass>) -> Option<&mut Socket<W>> {
        let pass = pass.filter(|p| p.start == self.start)?;
        self.list.iter_mut().find(|s| s.id == pass.id)
    }

    pub fn remove(&mut self, pass: Option<&Pass>) -> Option<ConnId> {
        let id = self.find(pass)?.id;
        self.list.retain(|s| s.id != id);
        self.changed = true;
        Some(id)
    }

    /// The ones still playing.
    pub fn open(&mut self) -> impl Iterator<Item = &mut Socket<W>> {
        self.list.iter_mut().filter(|s| !s.closed)
    }

    /// Call every tick.
    pub fn tick(&mut self) {
        for s in &mut self.list {
            s.quiet += 1;
            s.allowance.tick();
        }
    }

    /// Takes one message, or says there have been too many.
    pub fn hear(socket: &mut Socket<W>) -> bool {
        socket.quiet = 0;
        socket.allowance.spend()
    }

    /// Forgets an address's sockets that have gone quiet, and returns them. When a line drops nobody says
    /// so, and the people on it can't come back while their old sockets take up all the room.
    pub fn clear(&mut self, home: &str) -> Vec<Socket<W>> {
        let (gone, list) =
            std::mem::take(&mut self.list).into_iter().partition(|s: &Socket<W>| s.home == home && s.quiet > QUIET);
        self.list = list;
        self.changed |= !gone.is_empty();
        gone
    }

    pub fn homes(&self) -> Homes {
        let mut homes = Homes::new();
        for s in self.list.iter().filter(|s| !s.home.is_empty()) {
            *homes.entry(s.home.clone()).or_default() += 1;
        }
        homes
    }

    pub fn news(&mut self) -> bool {
        std::mem::take(&mut self.changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seat(s: &mut Sockets<&'static str>, ws: &'static str, home: &str) -> Pass {
        let pass = s.next_pass();
        s.add(&pass, ws, home.into());
        pass
    }

    #[test]
    fn a_socket_from_before_a_restart_is_nobody() {
        let mut before = Sockets::new("one".into());
        let old = seat(&mut before, "old", "a");
        let mut after = Sockets::new("two".into());
        let new = seat(&mut after, "new", "b");
        // The numbers repeat, which is what makes this matter.
        assert_eq!(old.id, new.id);
        assert!(after.find(Some(&old)).is_none());
        assert_eq!(after.remove(Some(&old)), None);
        assert_eq!(after.find(Some(&new)).map(|s| s.ws), Some("new"));
        assert!(after.find(None).is_none());
    }

    #[test]
    fn a_socket_told_to_go_counts_until_it_has_gone() {
        let mut s = Sockets::new("one".into());
        let (a, _) = (seat(&mut s, "a", "home"), seat(&mut s, "b", "home"));
        s.find(Some(&a)).unwrap().closed = true;
        assert_eq!(s.open().count(), 1);
        assert_eq!(s.homes().get("home"), Some(&2));
        s.remove(Some(&a));
        assert_eq!(s.homes().get("home"), Some(&1));
    }

    #[test]
    fn only_quiet_sockets_from_a_crowded_address_make_way() {
        let mut s = Sockets::new("one".into());
        let (dead, live, other) = (seat(&mut s, "dead", "a"), seat(&mut s, "live", "a"), seat(&mut s, "other", "b"));
        for _ in 0..=QUIET {
            s.tick();
            assert!(Sockets::hear(s.find(Some(&live)).unwrap()));
        }
        s.news();
        assert_eq!(s.clear("a").iter().map(|s| s.ws).collect::<Vec<_>>(), ["dead"]);
        assert!(s.news() && s.find(Some(&dead)).is_none());
        assert!(s.find(Some(&live)).is_some() && s.find(Some(&other)).is_some());
        assert_eq!(s.homes().get("a"), Some(&1));
    }
}
