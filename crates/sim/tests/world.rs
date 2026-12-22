use snowblower_sim::config::*;
use snowblower_sim::drive::{Body, cell_at};
use snowblower_sim::maps;
use snowblower_sim::world::*;

/// A round on `map` with no bots and `n` players parked out of each other's way.
fn world(map: usize, n: usize) -> World {
    let mut w = World::new(7);
    w.start_round(map);
    for i in 0..n {
        w.join(i as u16, false).unwrap();
    }
    for _ in 0..GHOST_TICKS + 1 {
        for p in w.players.iter_mut().flatten() {
            p.body.v = 0.0;
        }
        w.step();
    }
    w.events.clear();
    w.clean();
    w
}

fn place(w: &mut World, slot: u8, x: f64, y: f64, h: f64, tier: usize, chute: u8) {
    let p = w.players[slot as usize].as_mut().unwrap();
    p.body = Body { x, y, h, v: 0.0 };
    p.want = h;
    p.tier = tier;
    p.chute = chute;
}

/// The tallies always agree with a count from scratch (the old build's bug: counting the same patch twice).
fn audit(w: &World) {
    assert_eq!(w.remaining, w.cells.iter().map(|c| (c & 15) as u32).sum::<u32>(), "remaining");
    for (n, z) in w.zones.iter().enumerate().filter(|(_, z)| !z.done) {
        let mut by = [0; SLOTS];
        for &i in &z.cells {
            let c = w.cells[i as usize];
            if c & 15 == 0 {
                by[(c >> 4) as usize] += 1;
            }
        }
        assert_eq!(by, z.by, "zone {n} owners");
        assert_eq!(by.iter().sum::<u32>(), z.cleared, "zone {n} cleared");
    }
}

#[test]
fn every_map_is_sound() {
    for (n, m) in maps::all().iter().enumerate() {
        let r = maps::rasterize(m);
        assert!((8..=12).contains(&m.zones.len()), "{}: GDD 12 asks for 8 to 12 zones", m.name);
        assert!((1..=4).contains(&m.fires.len()));
        assert!(m.spawns.len() >= MAX_PLAYERS);
        // Zones don't overlap: each keeps every open cell its rects cover.
        for (zi, z) in m.zones.iter().enumerate() {
            let area: f64 = z.rects.iter().map(|r| r.w * r.h).sum();
            let cells = r.zone.iter().filter(|&&v| v as usize == zi + 1).count() as f64 * CELL * CELL;
            assert!(cells > area * 0.8 && cells <= area, "{} {}: {cells} of {area}", m.name, z.name);
        }
        let mut w = World::new(1);
        w.start_round(n);
        for &(x, y, _) in &m.spawns {
            let big = TIERS[4].radius;
            let free = snowblower_sim::drive::collide(x, y, big, &m.solids);
            assert_eq!(free, (x, y), "{}: spawn {x},{y} is inside something", m.name);
            for t in 0..m.zones.len() + m.fires.len() {
                assert!(w.nav.distance(t, x, y) < 300.0, "{}: no way from {x},{y} to target {t}", m.name);
            }
        }
    }
}

#[test]
fn snow_is_only_moved_never_made() {
    let mut w = World::new(3);
    w.fill(8);
    for _ in 0..20 * 100 {
        let before = w.remaining;
        w.step();
        // A wipeout's mound is the one new snow (60 units).
        let mounds = w.events.iter().filter(|e| matches!(e, Event::Wipe { .. })).count() as u32;
        let air: f64 = w.players.iter().flatten().map(|p| p.blow).sum();
        assert!(w.remaining as f64 <= before as f64 + 60.0 * mounds as f64 + 900.0 + air);
        w.events.clear();
    }
    assert!(w.remaining <= w.initial + 600);
    audit(&w);
}

#[test]
fn tallies_hold_through_whole_rounds_of_bots() {
    for map in 0..3 {
        let mut w = World::new(11 + map as u64);
        w.start_round(map);
        w.fill(10);
        for t in 0..20 * 320 {
            w.step();
            if t % 200 == 0 {
                audit(&w);
            }
        }
        assert!(w.round >= 3, "a new round starts by itself");
    }
}

#[test]
fn rounds_end_in_a_few_minutes() {
    for map in 0..3 {
        let mut w = World::new(5);
        w.start_round(map);
        w.fill(8);
        while w.phase == Phase::Play {
            w.step();
            assert!(w.tick - w.started < (SUN_AT + SUN_FOR) * TICK_HZ, "{} drags on", w.map().name);
        }
        assert!(w.tick - w.started > 90 * TICK_HZ, "{} is over too soon", w.map().name);
        assert!(w.zones.iter().filter(|z| z.done).count() * 10 >= w.zones.len() * 7);
    }
}

#[test]
fn driving_clears_a_lane_in_your_colour_and_throws_it() {
    let mut w = world(0, 1);
    place(&mut w, 1, 60.0, 10.0, std::f64::consts::FRAC_PI_2, 1, 4);
    let ahead = cell_at(60.0, 14.0).unwrap();
    assert!(w.cells[ahead] & 15 > 0);
    for _ in 0..30 {
        w.step();
    }
    assert_eq!(w.cells[ahead], 1 << 4, "clear, and slot 1's");
    // Heading south, right is west.
    let thrown = w.cells.iter().enumerate().filter(|(_, c)| **c >> 4 == 1 && **c & 15 > 0);
    let (mut n, mut west) = (0, 0);
    for (i, _) in thrown {
        n += 1;
        west += (centre(i).0 < 60.0) as usize;
    }
    assert!(n > 20 && west == n, "{west} of {n} thrown to the right");
}

#[test]
fn a_zone_is_found_finished_shared_and_locked() {
    let mut w = world(0, 2);
    let z = 2;
    let cells = w.zones[z].cells.clone();
    // Player 1 has done three quarters; player 2 drives in and finishes.
    place(&mut w, 1, 10.0, 60.0, 0.0, 0, 0);
    for &i in cells.iter().filter(|&&i| centre(i as usize).1 < 67.0) {
        w.cells[i as usize] = 1 << 4;
    }
    recount(&mut w);
    place(&mut w, 2, 57.0, 68.5, 0.0, 4, 4);
    let mut done = None;
    for _ in 0..40 {
        w.step();
        done = done.or(w.events.iter().find_map(|e| match e {
            Event::Done { zone: 2, slot, finisher, shares } => Some((*slot, *finisher, shares.clone())),
            _ => None,
        }));
    }
    let (top, finisher, shares) = done.expect("finished");
    assert_eq!((top, finisher), (1, 2));
    let points = |s| shares.iter().find(|x| x.slot == s).unwrap().points as f64;
    let value = cells.len() as f64;
    assert!((points(1) + points(2) - value * 1.2).abs() < 2.0, "value plus a fifth to the finisher");
    assert!(points(1) > points(2));
    assert!(w.events.contains(&Event::Found { zone: 2, slot: 2 }));
    assert!(cells.iter().all(|&i| w.cells[i as usize] == 1 << 4), "the whole zone takes the leader's colour");
    // Locked: snow thrown in melts, and the patches don't change hands.
    place(&mut w, 2, 64.0, 74.0, 0.0, 4, 0);
    for _ in 0..60 {
        w.step();
    }
    assert!(cells.iter().all(|&i| w.cells[i as usize] == 1 << 4));
}

fn recount(w: &mut World) {
    w.remaining = w.cells.iter().map(|c| (c & 15) as u32).sum();
    for z in &mut w.zones {
        z.by = [0; SLOTS];
        for &i in &z.cells {
            let c = w.cells[i as usize];
            if c & 15 == 0 {
                z.by[(c >> 4) as usize] += 1;
            }
        }
        z.cleared = z.by.iter().sum();
        z.top = (1..SLOTS).max_by_key(|&s| z.by[s]).filter(|&s| z.by[s] > 0).unwrap_or(0) as u8;
    }
}

#[test]
fn burying_a_patch_undoes_it_until_someone_clears_it_again() {
    let mut w = world(0, 2);
    let i = cell_at(64.0, 64.0).unwrap();
    w.cells[i] = 1 << 4;
    recount(&mut w);
    assert_eq!(w.zones[2].by[1], 1);
    // Player 2 drives past throwing left (north) onto it.
    place(&mut w, 1, 10.0, 10.0, 0.0, 0, 0);
    place(&mut w, 2, 56.0, 70.5, 0.0, 1, 0);
    for _ in 0..45 {
        w.step();
    }
    assert!(w.cells[i] & 15 > 0 && w.cells[i] >> 4 == 2, "covered in player 2's snow");
    assert_eq!(w.zones[2].by[1], 0);
    audit(&w);
}

#[test]
fn fresh_snow_jams_stalls_then_buries() {
    let mut w = world(0, 2);
    let mut seen = Vec::new();
    let mut tier = 0;
    for t in 0..200 {
        // Hold the target in place just right of where player 2 sweeps back and forth.
        place(&mut w, 1, 64.0, 80.0, 0.0, 2, 2);
        w.players[1].as_mut().unwrap().xp = TIERS[2].xp;
        if t % 12 == 0 {
            for c in w.cells.iter_mut().filter(|c| **c & 15 == 0) {
                *c = 5;
            }
            recount(&mut w);
            place(&mut w, 2, 61.0, 67.0, 0.0, 4, 4);
            w.players[2].as_mut().unwrap().body.v = 6.0;
        }
        w.step();
        seen.append(&mut w.events);
        if seen.iter().any(|e| matches!(e, Event::Wipe { .. })) {
            tier = w.players[1].as_ref().unwrap().tier;
            break;
        }
    }
    let stall = seen.iter().position(|e| *e == Event::Stall { slot: 1, by: 2 }).expect("stalled");
    let wipe = seen.iter().position(|e| *e == Event::Wipe { slot: 1, by: 2 }).expect("buried");
    assert!(stall < wipe);
    assert_eq!(tier, 1, "a wipeout costs one tier (GDD 17.5)");
    let score = w.players[1].as_ref().unwrap().score;
    for _ in 0..BURIED_TICKS + 1 {
        w.step();
    }
    let p = w.players[1].as_ref().unwrap();
    assert_eq!(p.status, Status::Ghost, "back at the edge, protected");
    assert!(p.score >= score, "a wipeout never costs score");
}

#[test]
fn fires_pay_burn_down_and_bank_up_when_overfull() {
    let mut w = world(0, 1);
    let f = w.map().fires[0];
    let mut full = 0.0f64;
    for t in 0..200 {
        if t % 10 == 0 {
            for c in w.cells.iter_mut().filter(|c| **c & 15 == 0) {
                *c = 8;
            }
            recount(&mut w);
            // Heading south past the fire, throwing left (east) into it.
            place(&mut w, 1, f.x - 14.0 + 0.5, f.y - 2.0, std::f64::consts::FRAC_PI_2, 4, 0);
        }
        w.step();
        full = full.max(w.fires[0]);
    }
    assert!(w.players[1].as_ref().unwrap().score > 50.0);
    assert!(full <= FIRE_HOLD);
    place(&mut w, 1, 4.0, 4.0, 0.0, 0, 0);
    for _ in 0..20 * 5 {
        w.step();
    }
    assert_eq!(w.fires[0], 0.0, "burned down");
}

#[test]
fn the_first_pass_from_every_spawn_reaches_a_zone() {
    let mut w = World::new(1);
    w.join(42, false).unwrap();
    let mut missed = Vec::new();
    for map in 0..w.maps.len() {
        for (x, y, h) in w.maps[map].spawns.clone() {
            w.start_round(map);
            place(&mut w, 1, x, y, h, 0, 4);
            for _ in 0..5 * TICK_HZ {
                w.step();
            }
            if !w.zones.iter().any(|z| z.by[1] > 0) {
                missed.push((w.map().name.to_string(), x, y, w.players[1].as_ref().unwrap().body));
            }
        }
    }
    assert!(missed.is_empty(), "{missed:?}");
}

#[test]
fn gold_rotates_only_on_capture_and_pays_every_contributor() {
    let mut w = world(0, 2);
    let gold = w.gold.unwrap();
    assert!(w.zones[gold].found);
    let other = (gold + 1) % w.zones.len();
    for &i in &w.zones[other].cells {
        w.cells[i as usize] = 1 << 4;
    }
    recount(&mut w);
    w.step();
    assert!(w.zones[other].done);
    assert_eq!(w.gold, Some(gold));
    let size = w.zones[gold].cells.len();
    for (k, &i) in w.zones[gold].cells.iter().enumerate() {
        w.cells[i as usize] = if k < size / 2 { 1 << 4 } else { 2 << 4 };
    }
    recount(&mut w);
    w.step();
    let shares = w
        .events
        .iter()
        .find_map(|e| match e {
            Event::Done { zone, shares, .. } if *zone as usize == gold => Some(shares),
            _ => None,
        })
        .unwrap();
    assert_eq!(shares.len(), 2);
    for share in shares {
        assert!((share.points as f64 - size as f64 * ZONE_VALUE * GOLD_MULTIPLIER / 2.0).abs() <= 1.0);
    }
    let next = w.gold.unwrap();
    assert!(w.zones[next].found && !w.zones[next].done);
    assert_eq!(gold_zone(w.round, &vec![true; w.zones.len()]), None);
    audit(&w);
}

#[test]
fn late_arrivals_get_reach_but_no_free_score() {
    let mut w = World::new(1);
    for (seconds, tier) in [(0, 0), (20, 1), (60, 2)] {
        w.tick = seconds * TICK_HZ;
        let s = w.join(42, false).unwrap();
        let p = w.players[s as usize].as_ref().unwrap();
        assert_eq!((p.tier, p.xp, p.score), (tier, TIERS[tier].xp, 0.0));
    }
    w.start_round(1);
    assert!(w.players.iter().flatten().all(|p| p.tier == 0 && p.xp == 0.0));
}
