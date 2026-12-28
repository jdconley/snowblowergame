use snowblower_sim::arena::*;
use snowblower_sim::config::*;
use snowblower_sim::wire;

fn bin(out: &[Out], to: ConnId) -> Vec<&Vec<u8>> {
    out.iter()
        .filter(|o| o.to.is_none() || o.to == Some(to))
        .filter_map(|o| if let Data::Binary(b) = &o.data { Some(b) } else { None })
        .collect()
}

fn code(id: ConnId) -> String {
    format!("{id:032x}")
}

#[test]
fn people_replace_bots_and_a_full_arena_says_no() {
    let mut a = Arena::new("t", 1);
    assert_eq!(a.world.count(), FILL);
    for i in 0..MAX_PLAYERS as u32 {
        assert!(a.connect(i, i as u16, None, code(i)).is_some(), "person {i}");
        assert_eq!(a.world.count(), FILL.max(i as usize + 1));
    }
    assert!(a.connect(99, 1, None, code(99)).is_none());
    assert!(a.world.players.iter().flatten().all(|p| !p.bot));
}

#[test]
fn a_dropped_player_comes_back_to_their_machine() {
    let mut a = Arena::new("t", 2);
    let out = a.connect(1, 5, None, code(1)).unwrap();
    let Data::Text(t) = &out[0].data else { panic!() };
    let v: serde_json::Value = serde_json::from_str(t).unwrap();
    let (slot, token) = (v["you"].as_u64().unwrap() as usize, v["resume"].as_str().unwrap().to_string());
    a.world.players[slot].as_mut().unwrap().score = 321.0;
    a.disconnect(1);
    for _ in 0..100 {
        a.tick();
    }
    let out = a.connect(2, 5, Some(&token), code(2)).unwrap();
    let Data::Text(t) = &out[0].data else { panic!() };
    assert_eq!(serde_json::from_str::<serde_json::Value>(t).unwrap()["you"], slot as u64);
    assert!(a.world.players[slot].as_ref().unwrap().score >= 321.0);
    // The old token is spent, and a stranger's doesn't work.
    a.disconnect(2);
    assert_eq!(a.connect(3, 5, Some(&token), code(3)).map(|_| a.people()), Some(2));
    // Nobody comes back: the machine goes.
    a.disconnect(3);
    for _ in 0..20 * 21 {
        a.tick();
    }
    assert_eq!(a.people(), 0);
    assert_eq!(a.world.count(), FILL);
}

#[test]
fn a_player_whose_old_connection_lingers_takes_their_seat_back() {
    let mut a = Arena::new("t", 7);
    let slot_of = |out: &[Out]| {
        let Data::Text(t) = &out[0].data else { panic!() };
        serde_json::from_str::<serde_json::Value>(t).unwrap()["you"].as_u64().unwrap() as usize
    };
    let slot = slot_of(&a.connect(0, 0, None, code(0)).unwrap());
    for i in 1..MAX_PLAYERS as u32 {
        a.connect(i, i as u16, None, code(i)).unwrap();
    }
    a.world.players[slot].as_mut().unwrap().score = 321.0;
    // Nobody told the arena that 0 has gone, and it's full.
    let out = a.connect(50, 0, Some(&code(0)), code(50)).expect("their own seat");
    assert_eq!(slot_of(&out), slot);
    assert!(a.world.players[slot].as_ref().unwrap().score >= 321.0);
    assert!(out.iter().any(|o| o.to == Some(0) && matches!(o.data, Data::Close(_))), "the old one is let go");
    assert_eq!((a.people(), a.connected()), (MAX_PLAYERS, MAX_PLAYERS));
    // The old connection's last words change nothing, and strangers still find it full.
    a.disconnect(0);
    assert_eq!(a.connected(), MAX_PLAYERS);
    assert!(a.connect(51, 1, Some("junk"), code(51)).is_none());
}

#[test]
fn a_code_to_come_back_with_is_the_one_given_and_says_nothing_about_the_world() {
    let welcome = |code: &str| {
        let mut a = Arena::new("t", 6);
        let out = a.connect(1, 5, None, code.into()).unwrap();
        let Data::Text(t) = &out[0].data else { panic!() };
        let v: serde_json::Value = serde_json::from_str(t).unwrap();
        (v["resume"].as_str().unwrap().to_string(), a.world.rng.bits())
    };
    let (one, other) = (welcome("one"), welcome("other"));
    assert_eq!((one.0.as_str(), other.0.as_str()), ("one", "other"));
    // The same seed plays the same round whatever the code.
    assert_eq!(one.1, other.1);
}

#[test]
fn inputs_apply_one_a_tick_and_are_acknowledged() {
    let mut a = Arena::new("t", 3);
    a.connect(1, 0, None, code(1)).unwrap();
    for s in 1..=3u16 {
        a.message(1, &wire::input_msg(s, 0.5, 1));
    }
    for s in 1..=3u16 {
        let out = a.tick();
        let snap = *bin(&out, 1).last().unwrap();
        assert_eq!(snap[0], wire::S_SNAP);
        assert_eq!(u16::from_le_bytes([snap[10], snap[11]]), s);
    }
    // Junk is ignored.
    a.message(1, &[]);
    a.message(1, &[1, 2]);
    a.message(1, &[1, 0, 0, 0, 0, 9]);
    a.message(1, &[2, 200]);
    a.tick();
}

#[test]
fn someone_who_walks_away_is_let_go() {
    let mut a = Arena::new("t", 4);
    a.connect(1, 0, None, code(1)).unwrap();
    let closed = (0..20 * 125).any(|s| {
        a.message(1, &wire::input_msg(s as u16, 0.0, 0));
        a.tick().iter().any(|o| o.data == Data::Close("idle"))
    });
    assert!(closed);
}

#[test]
fn a_snapshot_stays_small() {
    let mut a = Arena::new("t", 5);
    a.connect(1, 0, None, code(1)).unwrap();
    let (mut total, mut n) = (0, 0);
    for _ in 0..20 * 120 {
        let out = a.tick();
        total += bin(&out, 1).iter().filter(|b| b[0] == wire::S_SNAP).map(|b| b.len()).sum::<usize>();
        n += 1;
    }
    let mean = total / n;
    assert!(mean < 1200, "{mean} bytes a tick");
}

#[test]
fn legacy_rules_disable_bonus_objectives() {
    let mut json = serde_json::to_value(RULES).unwrap();
    assert_eq!(json.as_object_mut().unwrap().remove("goldRush"), Some(serde_json::Value::Bool(true)));
    let old = serde_json::from_value::<Rules>(json).unwrap();
    assert!(!old.gold_rush);
}

fn finish(a: &mut Arena) -> Vec<Out> {
    // Cross the melt threshold on the next step without changing the standings.
    a.world.initial = a.world.remaining * 12;
    a.tick()
}

fn next_map(a: &mut Arena) {
    for _ in 0..COUNTDOWN * TICK_HZ {
        a.tick();
    }
}

#[test]
fn wins_raise_the_next_field_and_a_loss_leaves_room_to_recover() {
    use snowblower_sim::bots::Difficulty;
    let mut a = Arena::new("t", 41);
    a.connect_at(1, 1, None, code(1), Some(Difficulty::OPENING)).unwrap();
    for (place, before, after) in [(1, 1, 2), (1, 2, 3), (3, 3, 2), (8, 2, 0), (8, 0, 0), (1, 0, 1)] {
        let mut ahead = place - 1;
        for p in a.world.players.iter_mut().flatten() {
            p.score = if !p.bot {
                500.0
            } else if ahead > 0 {
                ahead -= 1;
                1000.0
            } else {
                0.0
            };
        }
        let out = finish(&mut a);
        assert_eq!(a.world.difficulty.level(), before);
        assert_eq!(result_level(&out, 1), after);
        next_map(&mut a);
        assert_eq!(a.world.difficulty.level(), after);
    }
    assert_eq!(Difficulty::STANDARD.after(1), Difficulty::STANDARD);
    assert!(Difficulty::from_level(6).is_none());
}

fn result_level(out: &[Out], id: ConnId) -> u8 {
    out.iter()
        .find_map(|o| {
            let Data::Text(t) = &o.data else { return None };
            let msg: serde_json::Value = serde_json::from_str(t).unwrap();
            let level = msg["e"]["bot_level"].as_u64()?;
            assert!(o.to.is_some());
            (o.to == Some(id)).then_some(level as u8)
        })
        .unwrap()
}

#[test]
fn people_share_the_field_but_only_bots_count_against_each_of_them() {
    use snowblower_sim::bots::Difficulty;
    let mut a = Arena::new("t", 42);
    a.connect_at(1, 1, None, code(1), Some(Difficulty::OPENING)).unwrap();
    a.tick();
    a.connect_at(2, 2, None, code(2), Some(Difficulty::STANDARD)).unwrap();
    assert_eq!(a.world.difficulty, Difficulty::OPENING);
    for p in a.world.players.iter_mut().flatten().filter(|p| !p.bot) {
        p.score = if p.name == 1 { 2000.0 } else { 1000.0 };
    }
    let out = finish(&mut a);
    assert_eq!(result_level(&out, 1), 2);
    assert_eq!(result_level(&out, 2), 5);
    next_map(&mut a);
    assert_eq!(a.world.difficulty.level(), 4);
    for _ in 0..=OPENING_SECONDS * TICK_HZ {
        a.tick();
    }
    a.connect_at(3, 3, None, code(3), Some(Difficulty::STANDARD)).unwrap();
    for p in a.world.players.iter_mut().flatten().filter(|p| p.bot) {
        p.score = 1000.0;
    }
    let out = finish(&mut a);
    assert_eq!(result_level(&out, 3), 5, "a late start shouldn't count");
    assert_eq!(result_level(&out, 2), 3);
}
