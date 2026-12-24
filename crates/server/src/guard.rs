//! What one address, and one socket, may ask of the server.

use std::net::{IpAddr, Ipv6Addr};

/// Sockets one address may hold open in a region. A home, a school or an office shares one address, so
/// this is room for three full games and two people over: a whole class can play.
pub const PER_ADDRESS: u32 = 32;

/// Bytes in a message. The longest a client sends is 6.
pub const MAX_MESSAGE: u32 = 64;

/// Messages a tick a socket may keep up. Clients send one, and now and then an emote.
const RATE: u32 = 2;
/// Messages that may arrive at once: ten seconds of play, for a phone whose signal came back.
const BURST: u32 = 200;

/// Who counts as one address: an IPv4 address, or an IPv6 /64, which is the least a home is given.
pub fn address(ip: &str) -> String {
    match ip.trim().parse().map(|ip: IpAddr| ip.to_canonical()) {
        Ok(IpAddr::V6(v6)) => {
            let [a, b, c, d, ..] = v6.segments();
            format!("{}/64", Ipv6Addr::new(a, b, c, d, 0, 0, 0, 0))
        }
        Ok(v4) => v4.to_string(),
        Err(_) => ip.to_owned(),
    }
}

/// How many more messages a socket may send.
pub struct Allowance(u32);

impl Default for Allowance {
    fn default() -> Self {
        Self(BURST)
    }
}

impl Allowance {
    pub fn tick(&mut self) {
        self.0 = (self.0 + RATE).min(BURST);
    }

    /// Takes one message, or says there have been too many.
    pub fn spend(&mut self) -> bool {
        let ok = self.0 > 0;
        self.0 = self.0.saturating_sub(1);
        ok
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snowblower_sim::config::{MAX_PLAYERS, TICK_HZ};
    use snowblower_sim::wire;

    #[test]
    fn an_ipv6_home_is_one_address() {
        assert_eq!(address("2001:db8:1:2::1"), address("2001:db8:1:2:ffff:ffff:ffff:ffff"));
        assert_ne!(address("2001:db8:1:2::1"), address("2001:db8:1:3::1"));
        assert_ne!(address("203.0.113.7"), address("203.0.113.8"));
        assert_eq!(address("::ffff:203.0.113.7"), address("203.0.113.7"));
        assert_eq!(address("junk"), "junk");
    }

    #[test]
    fn a_full_game_and_several_more_fit_in_one_house() {
        const { assert!(PER_ADDRESS as usize >= MAX_PLAYERS + 5) };
    }

    #[test]
    fn what_clients_send_fits() {
        assert!(wire::input_msg(u16::MAX, 3.0, 4).len() * 4 <= MAX_MESSAGE as usize);
    }

    #[test]
    fn steady_play_never_runs_out_and_a_flood_does() {
        let mut a = Allowance::default();
        for t in 0..TICK_HZ * 600 {
            a.tick();
            // An input every tick, and an emote every second.
            assert!(a.spend() && (t % TICK_HZ != 0 || a.spend()), "tick {t}");
        }
        // Eight seconds of signal loss, delivered at once.
        assert!((0..TICK_HZ * 8).all(|_| a.spend()));

        let mut a = Allowance::default();
        let cut_off = (0..TICK_HZ * 60).find(|_| {
            a.tick();
            !(0..5).all(|_| a.spend())
        });
        assert!(cut_off.is_some_and(|t| t < TICK_HZ * 5), "100 a second went on until {cut_off:?}");
    }
}
