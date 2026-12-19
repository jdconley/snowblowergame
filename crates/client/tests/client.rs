use snowblower_client::game::{Game, Mode};
use snowblower_client::mesh;
use snowblower_client::scene::{INSTANCE, UNIFORMS};
use snowblower_sim::arena::{Arena, Data};
use snowblower_sim::config::*;
use std::collections::VecDeque;

const FRAME: f64 = 1.0 / 60.0;

fn deliver(g: &mut Game, d: &Data) {
    match d {
        Data::Text(t) => g.text(t),
        Data::Binary(b) => g.binary(b),
        Data::Close(_) => {}
    }
}

#[test]
fn names_match_the_models() {
    let m = mesh::models();
    assert_eq!(m.iter().map(|m| m.name).collect::<Vec<_>>(), mesh::NAMES);
    assert!(m.iter().all(|m| !m.mesh.is_empty()));
}

#[test]
fn the_title_screen_draws_itself() {
    let mut g = Game::new(3);
    g.scene.view = (1280.0, 720.0);
    for _ in 0..120 {
        g.frame(FRAME);
    }
    let s = &g.scene;
    assert_eq!(s.uniforms.len(), UNIFORMS);
    assert!(s.uniforms.iter().chain(&s.instances).all(|f| f.is_finite()));
    let count: u32 = s.batches.chunks(3).map(|b| b[2]).sum();
    assert_eq!(s.instances.len(), count as usize * INSTANCE);
    assert!(count >= 8, "{count}");
    assert!(g.scene.marks.len() >= 6);
    assert_eq!(g.mode, Mode::Watch);
}

#[test]
fn the_screen_and_the_ground_agree() {
    let mut g = Game::new(3);
    g.scene.view = (900.0, 500.0);
    g.frame(FRAME);
    let mid = g.scene.ground(0.5, 0.5);
    let (l, r) = (g.scene.ground(0.2, 0.5), g.scene.ground(0.8, 0.5));
    assert!((mid.0 * 2.0 - l.0 - r.0).abs() < 1e-3 && r.0 > l.0 + 10.0);
    assert!(g.scene.ground(0.5, 0.9).1 > mid.1 + 3.0);
}

/// A server across a network that takes `lag` each way, and a player who keeps turning.
fn online(lag: f64, seconds: f64) -> (Game, f64, f64) {
    let mut arena = Arena::new("test", 11);
    let mut g = Game::new(5);
    g.online();
    let (mut down, mut up) = (VecDeque::new(), VecDeque::new());
    for o in arena.connect(7, 3, None).unwrap() {
        down.push_back((lag, o.data));
    }
    let (mut now, mut next) = (0.0, 0.0);
    let (mut worst, mut slips) = (0.0f64, Vec::new());
    while now < seconds {
        now += FRAME;
        while up.front().is_some_and(|m: &(f64, Vec<u8>)| m.0 <= now) {
            arena.message(7, &up.pop_front().unwrap().1);
        }
        while next <= now {
            next += DT;
            for o in arena.tick() {
                down.push_back((now + lag, o.data));
            }
        }
        while down.front().is_some_and(|m: &(f64, Data)| m.0 <= now) {
            let before = g.own.slip;
            deliver(&mut g, &down.pop_front().unwrap().1);
            let slip = (g.own.slip.0 - before.0).hypot(g.own.slip.1 - before.1);
            if now > 1.0 {
                worst = worst.max(slip);
                slips.push(slip);
            }
        }
        // Turn a corner every second and a half, as people do.
        g.want = ((now / 1.5) as i32 % 4) as f64 * 1.4 - 2.0;
        g.frame(FRAME);
        for m in g.out.drain(..) {
            up.push_back((now + lag, m));
        }
    }
    slips.sort_by(f64::total_cmp);
    let p95 = slips[slips.len() * 95 / 100];
    (g, worst, p95)
}

#[test]
fn prediction_holds_up_across_a_network() {
    for lag in [0.0, 0.04, 0.12] {
        let (g, worst, p95) = online(lag, 20.0);
        println!("lag {lag}: worst correction {worst:.3} m, p95 {p95:.3} m");
        assert!(g.unit(g.you).is_some());
        // Other machines' snow is the one thing that can't be predicted.
        assert!(p95 < 0.08, "lag {lag}: p95 {p95}");
        assert!(worst < 1.6, "lag {lag}: worst {worst}");
    }
}

#[test]
fn the_client_snow_matches_the_server() {
    let mut arena = Arena::new("test", 4);
    let mut g = Game::new(5);
    g.online();
    for o in arena.connect(1, 3, None).unwrap() {
        deliver(&mut g, &o.data);
    }
    for _ in 0..TICK_HZ * 320 {
        for o in arena.tick() {
            deliver(&mut g, &o.data);
        }
    }
    assert!(arena.world.round > 1, "a round should have turned over");
    assert_eq!(g.round, arena.world.round);
    assert!(g.cells == arena.world.cells, "snow differs");
}

#[test]
fn a_solo_game_plays() {
    let mut g = Game::new(8);
    g.solo(12);
    for k in 0..60 * 20 {
        g.want = (k / 120) as f64;
        g.chute = (k / 200 % 5) as u8;
        g.frame(FRAME);
    }
    assert!(g.unit(g.you).unwrap().score > 0);
    assert!(g.out.is_empty());
}

#[test]
fn junk_from_the_network_is_ignored() {
    let mut g = Game::new(8);
    g.text("{\"t\":\"nope\"}");
    g.text("");
    for n in 0..80 {
        g.binary(&vec![1; n]);
        g.binary(&vec![2; n]);
        g.binary(&vec![255; n]);
    }
    g.frame(FRAME);
}

/// Drives a solo game one way until it's against the edge of the map. Returns the least room, in metres, between the
/// machine and either side of the screen, and the furthest west and east the machine and the camera got.
fn drive(view: (f32, f32), want: f64) -> (f64, [f64; 2], [f64; 2]) {
    let mut g = Game::new(8);
    g.scene.view = view;
    g.solo(12);
    let (mut room, mut went, mut looked) = (f64::MAX, [f64::MAX, 0.0], [f64::MAX, 0.0]);
    for k in 0..60 * 30 {
        g.want = want;
        g.frame(FRAME);
        if k < 120 || g.unit(g.you).is_none_or(|u| u.status != 0) {
            continue;
        }
        let b = g.own_pose();
        // The row of the screen the machine is on: nearer rows show less ground.
        let (mut top, mut low) = (0.0, 1.0);
        for _ in 0..30 {
            let mid = (top + low) / 2.0;
            if g.scene.ground(0.5, mid).1 < b.y { top = mid } else { low = mid }
        }
        room = room.min(b.x - g.scene.ground(0.0, top).0).min(g.scene.ground(1.0, top).0 - b.x);
        let mid = g.scene.ground(0.5, 0.5).0;
        went = [went[0].min(b.x), went[1].max(b.x)];
        looked = [looked[0].min(mid), looked[1].max(mid)];
    }
    (room, went, looked)
}

#[test]
fn a_machine_stays_on_a_narrow_screen_at_the_edges() {
    use std::f64::consts::{FRAC_PI_4, PI};
    // A phone upright, along each side; then a tablet, and the narrowest window there's an answer for.
    let (phone, tablet, sliver) = ((402.0, 874.0), (834.0, 1194.0), (300.0, 1000.0));
    for (view, want) in [(phone, PI), (phone, FRAC_PI_4), (tablet, -FRAC_PI_4), (sliver, 3.0 * FRAC_PI_4)] {
        let (room, went, _) = drive(view, want);
        assert!(went[0] < 3.0 || went[1] > 125.0, "{view:?} {want} never reached the edge: {went:?}");
        assert!(room > 2.0, "{view:?} {want}: {room}");
    }
}

#[test]
fn a_wide_screen_still_shows_little_past_the_edge() {
    use std::f64::consts::{FRAC_PI_4, PI};
    for want in [FRAC_PI_4, PI] {
        let (_, went, looked) = drive((1280.0, 720.0), want);
        assert!(went[0] < 3.0 || went[1] > 125.0, "{want} never reached the edge: {went:?}");
        assert!(looked[0] > 8.99 && looked[1] < 119.01, "{looked:?}");
    }
}
