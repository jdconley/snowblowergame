//! Plays bot rounds on every map and prints what the design cares about (GDD 19.3, 26): how long rounds
//! last, where points come from, and how often machines stall and get buried.
//!
//! cargo run --release -p snowblower-tools --bin balance -- [rounds per map]

use snowblower_sim::config::*;
use snowblower_sim::world::{Event, Phase, World};

fn main() {
    let rounds: u64 = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(4);
    let clock = std::time::Instant::now();
    let mut ticks = 0u64;
    println!(
        "{:<11}{:>6}{:>5}{:>7}{:>7}{:>7}{:>7}  {:<16}{:>6}{:>6}  tier times (median s)",
        "map", "secs", "sun", "zones", "zone%", "other%", "best", "tiers at end", "stall", "bury"
    );
    for map in 0..3 {
        for seed in 0..rounds {
            let mut w = World::new(seed * 77 + map as u64);
            w.start_round(map);
            w.fill(8);
            w.events.clear();
            let (mut stalls, mut wipes, mut zones, mut zone_points) = (0, 0, 0, 0u32);
            let mut left: Vec<String> = Vec::new();
            let mut first_zone = None;
            let mut last_zone = 0.0;
            let mut gold_zones = 0;
            let mut done = vec![false; w.zones.len()];
            let mut reached: [Vec<f64>; 5] = Default::default();
            while w.phase == Phase::Play {
                w.step();
                ticks += 1;
                w.clean();
                let secs = (w.tick - w.started) as f64 * DT;
                if (w.tick - w.started).is_multiple_of(30 * TICK_HZ) {
                    left.push(format!("{:.0}", w.remaining as f64 / w.initial as f64 * 100.0));
                }
                for e in w.events.drain(..) {
                    match e {
                        Event::Stall { .. } => stalls += 1,
                        Event::Wipe { .. } => wipes += 1,
                        Event::Tier { tier, .. } => reached[tier as usize].push(secs),
                        Event::Done { zone, shares, .. } => {
                            first_zone.get_or_insert(secs);
                            if gold_zone(w.round, &done) == Some(zone as usize) {
                                gold_zones += 1;
                            }
                            done[zone as usize] = true;
                            zones += 1;
                            last_zone = secs;
                            zone_points += shares.iter().map(|s| s.points).sum::<u32>();
                        }
                        _ => {}
                    }
                }
            }
            let total: f64 = w.players.iter().flatten().map(|p| p.score).sum();
            let best = w.players.iter().flatten().map(|p| p.score).fold(0.0, f64::max);
            let mut tiers: Vec<usize> = w.players.iter().flatten().map(|p| p.tier).collect();
            tiers.sort();
            let secs = (w.tick - w.started) as f64 * DT;
            let med = |v: &mut Vec<f64>| {
                v.sort_by(f64::total_cmp);
                v.get(v.len() / 2).map_or("-".into(), |s| format!("{s:.0}"))
            };
            let times: Vec<String> = reached[1..].iter_mut().map(med).collect();
            println!(
                "{:<11}{:>6.0}{:>5}{:>7}{:>6.0}%{:>6.0}%{:>7.0}  {:<16}{:>6}{:>6}  {:<15} {gold_zones} gold, first/last zone {:.0}/{last_zone:.0}s, snow% each 30s: {}",
                w.map().id,
                secs,
                if w.sun.is_some() { "yes" } else { "" },
                format!("{}/{}", zones, w.zones.len()),
                zone_points as f64 / total * 100.0,
                (total - zone_points as f64) / total * 100.0,
                best,
                tiers.iter().map(|t| t.to_string()).collect::<String>(),
                stalls,
                wipes,
                times.join(" "),
                first_zone.unwrap_or_default(),
                left.join(" ")
            );
        }
    }
    println!("{:.1} us a tick", clock.elapsed().as_micros() as f64 / ticks as f64);
}
