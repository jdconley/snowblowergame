//! Compare a slower driver against seven bots, then let the arena adjust after each result.
//! cargo run --release -p snowblower-tools --bin learning -- [starts per map]

use snowblower_sim::arena::{Arena, Data};
use snowblower_sim::bots::{self, Brain, Difficulty};
use snowblower_sim::config::*;
use snowblower_sim::rng::Rng;
use snowblower_sim::wire;
use snowblower_sim::world::{Event, Phase};

fn game(seed: u64, difficulty: Difficulty) -> (Arena, usize) {
    let mut a = Arena::new("test", seed);
    a.connect_at(1, 0, None, String::new(), Some(difficulty)).unwrap();
    let slot = a.world.players.iter().position(|p| p.as_ref().is_some_and(|p| !p.bot)).unwrap();
    (a, slot)
}

// Wait four seconds, then sample an experienced bot's steering and aim every 0.8s.
// This measures the cost of reacting slowly, not how well a person understands the map.
fn drive(a: &mut Arena, slot: usize, seed: u64) -> usize {
    let mut brain = Brain::default();
    let mut rng = Rng::new(seed);
    while a.world.phase == Phase::Play {
        let w = &mut a.world;
        let tick = w.tick - w.started;
        if tick >= TICK_HZ * 4 {
            let (want, chute) = bots::think(w, slot, &mut brain, &mut rng);
            if tick.is_multiple_of(16) {
                a.message(1, &wire::input_msg(0, want, chute));
            }
        }
        let updates = a.tick();
        if matches!(a.world.phase, Phase::Over(_)) {
            for update in updates {
                if let Data::Text(t) = update.data {
                    let msg: serde_json::Value = serde_json::from_str(&t).unwrap();
                    if let Ok(Event::Over { results, .. }) = serde_json::from_value(msg["e"].clone()) {
                        return 1 + results.iter().position(|r| r.slot as usize == slot).unwrap();
                    }
                }
            }
        }
    }
    panic!("missing results")
}

fn series(seeds: &[u64]) -> (usize, usize, usize) {
    let (mut losses, mut comebacks, mut arcs) = (0, 0, 0);
    for &seed in seeds {
        let (mut a, slot) = game(seed, Difficulty::OPENING);
        let mut wins = [false; 5];
        for (i, win) in wins.iter_mut().enumerate() {
            while a.world.phase != Phase::Play {
                a.tick();
            }
            *win = drive(&mut a, slot, seed + i as u64) == 1;
        }
        for pair in wins.windows(2) {
            if !pair[0] {
                losses += 1;
                comebacks += usize::from(pair[1]);
            }
        }
        arcs += usize::from(wins.windows(3).any(|w| w == [true, false, true]));
    }
    (losses, comebacks, arcs)
}

fn main() {
    let rounds: usize = std::env::args().nth(1).and_then(|a| a.parse().ok()).unwrap_or(10).max(1);
    // World::new draws the map first. Use the very same opening position for every level.
    let mut seeds = [vec![], vec![], vec![]];
    for seed in 0.. {
        let map = Rng::new(seed).below(seeds.len());
        if seeds[map].len() < rounds {
            seeds[map].push(seed);
        }
        if seeds.iter().all(|s| s.len() == rounds) {
            break;
        }
    }
    let count = seeds.len() * rounds;
    std::thread::scope(|s| {
        let mut handles = Vec::new();
        for level in 0..=Difficulty::STANDARD.level() {
            let starts = &seeds;
            handles.push(s.spawn(move || {
                let mut wins = [0; 3];
                let (mut podium, mut seconds, mut wipes) = (0, 0, 0);
                for (map, seeds) in starts.iter().enumerate() {
                    for &seed in seeds {
                        let (mut a, slot) = game(seed, Difficulty::from_level(level).unwrap());
                        assert_eq!(a.world.map, map);
                        let place = drive(&mut a, slot, seed);
                        wins[map] += usize::from(place == 1);
                        podium += usize::from(place <= 3);
                        seconds += (a.world.tick / TICK_HZ) as usize;
                        wipes += usize::from(a.world.players[slot].as_ref().unwrap().wiped);
                    }
                }
                format!(
                    "level {level}: {wins:?} wins, {}/{count}, podium {podium}, wiped {wipes}, avg {}s",
                    wins.iter().sum::<usize>(),
                    seconds / count
                )
            }));
        }
        for h in handles {
            println!("{}", h.join().unwrap());
        }
        let series = seeds.each_ref().map(|starts| s.spawn(|| series(starts)));
        let (mut losses, mut comebacks, mut arcs) = (0, 0, 0);
        for h in series {
            let (l, c, a) = h.join().unwrap();
            losses += l;
            comebacks += c;
            arcs += a;
        }
        println!(
            "five-round series: won {comebacks}/{losses} rematches after a loss, {arcs}/{count} included win-loss-win"
        );
    });
}
