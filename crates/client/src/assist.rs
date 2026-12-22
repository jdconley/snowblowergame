//! One-thumb play. Pick an ordinary chute stop from the same snapshot the player sees.
use crate::career::Strategy;
use crate::game::Game;
use crate::net::Unit;
use snowblower_sim::drive::Body;
use snowblower_sim::wire::{ST_BURIED, ST_GHOST};
use snowblower_sim::world::{disc, throw_target};

pub fn choose(g: &Game, b: &Body, me: &Unit, want: f64) -> u8 {
    let strategy = g.career.strategy();
    let tier = &g.rules.tiers[me.tier as usize];
    let mut best = f64::NEG_INFINITY;
    let mut stop = g.chute;
    for (k, &offset) in g.rules.chute.iter().enumerate() {
        let angle = b.h + offset;
        let (x, y, range) = throw_target(&g.raster, b.x, b.y, angle, tier.range);
        let mut score = ground(g, x, y, tier.splash);
        // Favor the sides, especially the one we're turning away from. Avoid short rebounds.
        score -= 18.0 * offset.cos() + 24.0 * (angle - want).cos().max(0.0);
        if range < tier.front + tier.splash {
            score -= 100.0;
        }
        let flight = g.rules.flight_base + g.rules.flight_per_m * range;
        if strategy != Strategy::Offense
            && me.status != ST_GHOST
            && g.snap.units.iter().any(|r| {
                if r.slot == me.slot || matches!(r.status, ST_GHOST | ST_BURIED) {
                    return false;
                }
                let reach = g.rules.tiers[r.tier as usize].radius + tier.splash * 0.7;
                let travel = r.v * flight;
                (r.x + travel * r.h.cos() - x).hypot(r.y + travel * r.h.sin() - y) < reach
            })
        {
            // Defense will pass up a fire for a clean shot. A blocked shot or one that
            // buries our own lane can still be too costly. Fires intercept even direct hits.
            score += if strategy == Strategy::Defense { 300.0 } else { 54.0 };
        }
        // A fire intercepts the whole throw. Favor its center to allow for range variation.
        for (f, &fill) in g.map.fires.iter().zip(&g.snap.fires) {
            let distance = (f.x - x).hypot(f.y - y);
            if distance < g.rules.fire_radius {
                score = if fill < 250 { 200.0 - distance * 12.0 } else { -50.0 };
                break;
            }
        }
        // Keep a good line through small changes in terrain.
        if k == g.chute as usize {
            score += 10.0;
        }
        if score > best {
            best = score;
            stop = k as u8;
        }
    }
    stop
}

/// Average over the splash so skimming a zone boundary doesn't bury half a freshly cleared lane.
fn ground(g: &Game, x: f64, y: f64, splash: f64) -> f64 {
    let mut total = 0.0;
    let mut count = 0;
    for i in disc(x, y, splash) {
        if g.raster.solid[i] {
            continue;
        }
        count += 1;
        let z = g.raster.zone[i] as usize;
        let state = if z == 0 { 0 } else { g.snap.zones.get(z - 1).map_or(0, |zone| zone.state) };
        if state == 2 {
            total += 32.0; // Heated ground melts the snow.
            continue;
        }
        if state == 1 {
            // Offense avoids even a partial splash in unfinished territory.
            total -= if g.career.strategy() == Strategy::Offense { 155.0 } else { 28.0 };
        }
        let (depth, owner) = (g.cells[i] & 15, g.cells[i] >> 4);
        if g.mine_until[i] > g.snap.tick || (depth == 0 && owner == g.you) {
            total -= 80.0;
        } else if depth == 0 && owner != 0 {
            // Covering a rival's claim gives us a second chance to take it.
            total += match g.career.strategy() {
                Strategy::Defense => 48.0,
                Strategy::Offense => 0.0,
                _ => 16.0,
            };
        } else {
            total += f64::from(depth);
        }
    }
    if count == 0 { -40.0 } else { total / f64::from(count) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::net::ZoneView;
    use snowblower_sim::drive::cell_at;
    use snowblower_sim::maps::Point;

    fn setup() -> (Game, Body, Unit) {
        let mut g = Game::new(7);
        g.you = 1;
        g.chute = 4;
        g.map.fires.clear();
        g.raster.solid.fill(false);
        g.raster.tall.fill(false);
        g.raster.zone.fill(0);
        g.snap.units.clear();
        g.cells.fill(6);
        (g, Body { x: 50.0, y: 50.0, ..Body::default() }, Unit { slot: 1, ..Unit::default() })
    }

    #[test]
    fn aims_for_open_fire_but_respects_walls_and_capacity() {
        let (mut g, b, me) = setup();
        g.map.fires.push(Point { x: 54.0, y: 50.0 });
        g.snap.fires = vec![0];
        assert_eq!(choose(&g, &b, &me, b.h), 2);
        g.snap.fires[0] = 255;
        assert_eq!(choose(&g, &b, &me, b.h), 4);
        g.snap.fires[0] = 0;
        g.raster.tall[cell_at(51.0, 50.0).unwrap()] = true;
        assert_eq!(choose(&g, &b, &me, b.h), 4);
    }

    #[test]
    fn holds_a_side_until_it_would_bury_our_work() {
        let (mut g, b, me) = setup();
        assert_eq!(choose(&g, &b, &me, b.h), 4);
        for i in disc(50.0, 54.0, 1.0) {
            g.cells[i] = g.you << 4;
        }
        assert_eq!(choose(&g, &b, &me, b.h), 0);
    }

    #[test]
    fn skips_active_zones_and_uses_heated_ground() {
        let (mut g, b, me) = setup();
        for i in disc(50.0, 54.0, 1.0) {
            g.raster.zone[i] = 1;
        }
        g.snap.zones = vec![ZoneView::default()];
        assert_eq!(choose(&g, &b, &me, b.h), 4);
        g.snap.zones[0].state = 1;
        assert_eq!(choose(&g, &b, &me, b.h), 0);
        g.chute = 0;
        g.snap.zones[0].state = 2;
        assert_eq!(choose(&g, &b, &me, b.h), 4);
    }

    #[test]
    fn offense_keeps_the_zone_clear_instead_of_taking_a_shot() {
        let (mut g, b, me) = setup();
        g.snap.zones = vec![ZoneView { state: 1, ..ZoneView::default() }];
        for i in disc(50.0, 54.0, 1.0) {
            g.raster.zone[i] = 1;
        }
        g.snap.units.push(Unit { slot: 2, x: 50.0, y: 54.0, ..Unit::default() });
        assert_eq!(choose(&g, &b, &me, b.h), 4);
        g.career.restore(br#"{"xp":100,"strategy":"offense"}"#);
        assert_eq!(choose(&g, &b, &me, b.h), 0);
    }

    #[test]
    fn defense_passes_up_a_fire_to_jam_a_rival_but_respects_shields() {
        let (mut g, b, me) = setup();
        g.map.fires.push(Point { x: 54.0, y: 50.0 });
        g.snap.fires = vec![0];
        g.snap.units.push(Unit { slot: 2, x: 50.0, y: 46.0, ..Unit::default() });
        assert_eq!(choose(&g, &b, &me, b.h), 2);
        g.career.restore(br#"{"xp":100,"strategy":"defense"}"#);
        assert_eq!(choose(&g, &b, &me, b.h), 0);
        g.snap.units[0].status = ST_GHOST;
        assert_eq!(choose(&g, &b, &me, b.h), 2);
    }

    #[test]
    fn leads_a_moving_rival_and_ignores_shields() {
        let (mut g, b, me) = setup();
        g.snap.units.push(Unit { slot: 2, x: 48.0, y: 46.0, v: 6.0, ..Unit::default() });
        assert_eq!(choose(&g, &b, &me, b.h), 0);
        g.snap.units[0].status = ST_GHOST;
        assert_eq!(choose(&g, &b, &me, b.h), 4);
    }
}
