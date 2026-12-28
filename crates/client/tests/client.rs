use snowblower_client::game::{Game, Mode};
use snowblower_client::hud::Sound;
use snowblower_client::mesh;
use snowblower_client::net::ZoneView;
use snowblower_client::pot;
use snowblower_client::scene::{INSTANCE, UNIFORMS};
use snowblower_sim::arena::{Arena, Data};
use snowblower_sim::config::*;
use snowblower_sim::world::{Event, Phase, World};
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
    for o in arena.connect(7, 3, None, "code".into()).unwrap() {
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
    for o in arena.connect(1, 3, None, "code".into()).unwrap() {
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

const VIEW: (f32, f32) = (1280.0, 720.0);

/// A solo game whose player has just waved the mouse about and left it at `to` from the middle.
fn with_mouse(to: (f32, f32)) -> Game {
    let mut g = Game::new(8);
    g.scene.view = VIEW;
    g.pointer.moved(5.0, 5.0);
    g.solo(12);
    point(&mut g, to);
    g
}

fn point(g: &mut Game, to: (f32, f32)) {
    g.pointer.moved(VIEW.0 / 2.0 + to.0, VIEW.1 / 2.0 + to.1);
}

/// How far the machine is from the middle of the screen, metres.
fn off_centre(g: &Game) -> f64 {
    let (mid, b) = (g.scene.ground(0.5, 0.5), g.own_pose());
    (b.x - mid.0).hypot(b.y - mid.1)
}

fn mark(g: &Game, kind: f32) -> Option<&[f32]> {
    g.scene.marks.chunks(6).find(|m| m[0] == kind)
}

#[test]
fn a_still_mouse_holds_its_heading_and_the_machine_stays_put() {
    // Each way in turn, for long enough to run into that edge of the map and along it.
    for to in [(300.0, 0.0), (-300.0, 0.0), (0.0, 300.0), (0.0, -300.0), (250.0, 120.0), (-60.0, -50.0)] {
        let mut g = with_mouse(to);
        g.frame(FRAME);
        let want = g.want;
        assert!((want - ((to.1 as f64 / 0.8076).atan2(to.0 as f64))).abs() < 0.01, "{to:?}: {want}");
        let mut worst = 0.0f64;
        for k in 0..60 * 24 {
            g.frame(FRAME);
            assert_eq!(g.want, want, "{to:?}, frame {k}");
            if k > 120 && g.unit(g.you).is_some_and(|u| u.status == 0) {
                worst = worst.max(off_centre(&g));
            }
        }
        println!("{to:?}: at most {worst:.2} m from the middle");
        assert!(worst < 4.0, "{to:?}: {worst}");
        assert!(mark(&g, 4.0).is_some());
    }
}

#[test]
fn distance_from_the_middle_does_not_matter() {
    let mut g = with_mouse((50.0, 40.0));
    g.frame(FRAME);
    let want = g.want;
    point(&mut g, (500.0, 400.0));
    g.frame(FRAME);
    assert!((g.want - want).abs() < 1e-6);
    // Through the middle: nothing to go on, so keep going.
    point(&mut g, (-10.0, 5.0));
    g.frame(FRAME);
    assert!((g.want - want).abs() < 1e-6);
}

#[test]
fn a_game_starts_the_way_the_machine_faces_until_the_mouse_moves() {
    let mut g = with_mouse((-300.0, 200.0));
    g.frame(FRAME);
    g.solo(12);
    while g.unit(g.you).is_none() {
        g.frame(FRAME);
    }
    let facing = g.own.body.h;
    for _ in 0..60 {
        point(&mut g, (-300.0, 200.0));
        g.frame(FRAME);
        assert!((g.want - facing).abs() < 0.01, "{} {facing}", g.want);
    }
    assert!(!g.mouse_steers() && mark(&g, 4.0).is_none());
    point(&mut g, (-290.0, 200.0));
    g.frame(FRAME);
    assert!(g.mouse_steers());
}

#[test]
fn without_a_mouse_the_camera_leads_and_nothing_points() {
    let mut g = Game::new(8);
    g.scene.view = VIEW;
    g.solo(12);
    g.want = std::f64::consts::PI;
    for _ in 0..60 * 20 {
        g.frame(FRAME);
        assert!(mark(&g, 4.0).is_none());
        let mid = g.scene.ground(0.5, 0.5);
        assert!(mid.0 > 8.99 && mid.0 < 119.01 && mid.1 > 8.99 && mid.1 < 125.51, "{mid:?}");
    }
}

#[test]
fn a_touch_player_starts_facing_the_first_zone_before_steering() {
    for seed in 1..=12 {
        let mut g = Game::new(seed);
        g.solo(12);
        g.frame(DT);
        let facing = g.own.body.h;
        assert_eq!(g.want, facing);
        let hud: serde_json::Value = serde_json::from_str(&snowblower_client::hud::json(&g)).unwrap();
        assert_eq!(hud["me"]["steered"], false);
        assert!(hud["focus"]["angle"].is_number());
        assert_eq!(hud["zones"].as_array().unwrap().iter().filter(|z| z["gold"] == true).count(), 1);
        for _ in 0..4 * TICK_HZ {
            g.frame(DT);
        }
        assert_eq!(g.want, facing);
    }
}

#[test]
fn bot_level_survives_a_relaunch_and_old_saves_use_wins() {
    use snowblower_sim::bots::Difficulty;
    let mut g = Game::new(1);
    assert_eq!(g.career.difficulty(), Difficulty::OPENING);
    g.career.restore(br#"{"rounds":40,"wins":0}"#);
    assert_eq!(g.career.difficulty(), Difficulty::OPENING);
    g.career.restore(br#"{"rounds":40,"wins":7}"#);
    assert_eq!(g.career.difficulty(), Difficulty::STANDARD);
    g.online();
    let mut arena = Arena::new("test", 11);
    for o in arena.connect_at(1, 3, None, "code".into(), Some(g.career.difficulty())).unwrap() {
        deliver(&mut g, &o.data);
    }
    for p in arena.world.players.iter_mut().flatten().filter(|p| p.bot) {
        p.score = 2000.0;
    }
    arena.world.initial *= 12;
    for o in arena.tick() {
        deliver(&mut g, &o.data);
    }
    let hud: serde_json::Value = serde_json::from_str(&snowblower_client::hud::json(&g)).unwrap();
    assert_eq!(hud["career"]["botLevel"], 3);
    let mut loaded = Game::new(2);
    loaded.career.restore(hud["career"]["save"].as_str().unwrap().as_bytes());
    assert_eq!(loaded.career.difficulty().level(), 3);
}

#[test]
fn only_played_results_bank_a_chain_and_replaying_results_cannot_double_pay() {
    use snowblower_sim::wire::Text;
    use snowblower_sim::world::{Event, Result, Share};
    let msg = |e| serde_json::to_string(&Text::Event { e: &e }).unwrap();
    let hud = |game: &Game| serde_json::from_str::<serde_json::Value>(&snowblower_client::hud::json(game)).unwrap();
    let mut g = Game::new(9);
    g.text(&msg(Event::Over {
        bot_level: None,
        results: vec![Result { slot: 1, score: 500, session: 500, streak: 1 }],
    }));
    assert_eq!(hud(&g)["career"]["rounds"], 0);
    g.solo(12);
    g.frame(DT);
    let slot = g.you;
    for zone in [0, 1] {
        g.text(&msg(Event::Done { zone, slot, finisher: slot, shares: vec![Share { slot, points: 250 }] }));
    }
    assert_eq!(hud(&g)["chain"]["count"], 2);
    assert_eq!(hud(&g)["career"]["xp"], 0);
    let over =
        msg(Event::Over { bot_level: None, results: vec![Result { slot, score: 500, session: 500, streak: 1 }] });
    g.text(&over);
    g.text(&over);
    let h = hud(&g);
    assert_eq!(h["career"]["rounds"], 1);
    assert_eq!(h["career"]["wins"], 1);
    assert_eq!(h["reward"]["chainXp"], 10);
    assert_eq!(h["reward"]["unlocked"], "Glacier");
    g.solo(12);
    let h = hud(&g);
    assert!(h["reward"].is_null() && h["chain"].is_null());
    assert_eq!(h["career"]["best"], 500);
}

#[test]
fn local_motion_spans_every_display_frame() {
    use snowblower_sim::drive::wrap;
    for fps in [120, 60, 90] {
        let mut g = Game::new(8);
        g.scene.view = (402.0, 874.0);
        g.solo(12);
        g.auto_chute = true;
        let dt = 1.0 / fps as f64;
        g.frame(DT);
        // Hold the stick in a continuous turn. Measure rendered poses, not just tick endpoints.
        let start = g.want;
        let mut still = 0;
        let mut worst_turn = 0.0_f64;
        let mut peak = 0.0_f64;
        for k in 0..fps * 2 {
            g.want = wrap(start + k as f64 * dt * 2.0);
            let a = g.own_pose();
            g.frame(dt);
            let b = g.own_pose();
            if k >= fps / 2 {
                let turn = wrap(b.h - a.h).abs();
                still += usize::from(turn < 0.001);
                worst_turn = worst_turn.max(turn);
                peak = peak.max((b.x - a.x).hypot(b.y - a.y));
            }
        }
        println!("{fps} Hz: {still} frozen headings, peak step {peak:.4} m, peak turn {worst_turn:.4} rad");
        assert!(still == 0 && worst_turn < 3.0 * dt && peak < 15.0 * dt);
    }
}

#[test]
fn local_motion_is_continuous_across_mid_frame_acknowledgements() {
    let mut arena = Arena::new("test", 11);
    let mut g = Game::new(5);
    g.online();
    for o in arena.connect(7, 3, None, "code".into()).unwrap().into_iter().chain(arena.tick()) {
        deliver(&mut g, &o.data);
    }
    for k in 0..40 {
        g.want = snowblower_sim::drive::wrap(g.want + 0.12);
        g.frame(DT);
        for m in g.out.drain(..) {
            arena.message(7, &m);
        }
        let delay = DT * (k % 6) as f64 / 6.0;
        g.frame(delay);
        let before = g.own_pose();
        for o in arena.tick() {
            deliver(&mut g, &o.data);
        }
        let after = g.own_pose();
        assert!((before.x - after.x).hypot(before.y - after.y) < 1e-8, "{k}: {before:?} → {after:?}");
        assert!(snowblower_sim::drive::wrap(before.h - after.h).abs() < 1e-8);
        // The next input is sent on the next tick.
        g.frame(DT - delay);
        for m in g.out.drain(..) {
            arena.message(7, &m);
        }
        for o in arena.tick() {
            deliver(&mut g, &o.data);
        }
    }
}

/// Whatever the snowball said just before a zone finished is what the zone then paid.
#[test]
fn the_snowball_is_worth_what_it_pays() {
    let (mut paid, mut shares_seen) = (0.0, 0);
    for map in 0..3 {
        let mut w = World::new(40 + map as u64);
        w.start_round(map);
        w.fill(8);
        while w.phase == Phase::Play {
            w.events.clear();
            let (cells, gold, tick) = (w.cells.clone(), w.gold, w.tick);
            w.step();
            w.clean();
            for e in &w.events {
                let Event::Done { zone, finisher, shares, .. } = e else { continue };
                let only =
                    |n: usize| ZoneView { state: if n == *zone as usize { 1 } else { 2 }, ..ZoneView::default() };
                let open: Vec<_> = (0..w.zones.len()).map(only).collect();
                let pots = pot::tally(&cells, &w.raster.zone, &open, gold.filter(|g| *g == *zone as usize));
                let value = zone_value(w.zones[*zone as usize].cells.len(), gold == Some(*zone as usize));
                for s in shares {
                    let bonus = if s.slot == *finisher { value * ZONE_FINISHER } else { 0.0 };
                    let (said, got) = (pots[s.slot as usize] as f64, s.points as f64 - bonus);
                    // The last sweep happens after the last count: a couple of rows of cells.
                    assert!((got - said).abs() < 45.0, "map {map} tick {tick}: said {said:.0}, paid {got:.0}");
                    (paid, shares_seen) = (paid + got, shares_seen + 1);
                }
            }
        }
    }
    assert!(shares_seen > 60 && paid > 20_000.0, "{shares_seen} shares, {paid:.0} points");
}

#[test]
fn a_snowball_grows_rolls_and_pours_into_the_score() {
    let mut g = Game::new(21);
    g.scene.view = (390.0, 844.0);
    g.demo(4, 21);
    let ball = mesh::NAMES.iter().position(|n| *n == "snowball").unwrap() as u32;
    let (mut top, mut grew, mut rolled) = (0.0f32, Vec::new(), false);
    for _ in 0..60 * 160 {
        let (had, banks) = (g.pots[g.you as usize], g.banks);
        g.sounds.clear();
        g.frame(FRAME);
        let pot = g.pots[g.you as usize];
        top = top.max(pot);
        grew.extend(g.sounds.iter().filter_map(|s| Sound::GROW.iter().position(|n| n == s)));
        rolled |= g.scene.batches.chunks(3).any(|b| b[0] == ball && b[2] == 1);
        if g.banks > banks {
            assert!(g.banked > 0 && pot < had, "paid {} but went {had} to {pot}", g.banked);
        }
        if g.snap.over {
            break;
        }
    }
    assert!(g.snap.over && rolled && g.banks > 1 && top > 200.0, "{} banks, {top} at most", g.banks);
    assert!(grew.contains(&0) && grew.iter().max() > Some(&2), "{grew:?}");
    // Nothing is left rolling once the round is over.
    assert_eq!(g.pots, [0.0; SLOTS]);
    assert!(!g.scene.batches.chunks(3).any(|b| b[0] == ball));
}

#[test]
fn nothing_rolls_behind_the_title_screen() {
    let mut g = Game::new(3);
    for _ in 0..60 * 20 {
        g.frame(FRAME);
    }
    assert_eq!((g.pots, g.banks), ([0.0; SLOTS], 0));
    assert!(!g.sounds.iter().any(|s| Sound::GROW.contains(s) || *s == Sound::Chip));
}
