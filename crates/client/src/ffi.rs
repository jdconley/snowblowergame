//! The C interface: the same functions are the web client's WASM exports and the iOS app's library.
//! Everything happens on one thread. Pointers from `sb_ptr` hold until the next call that takes a client.

use crate::game::{Game, Mode};
use crate::hud;
use crate::scene::Scene;

pub struct Client {
    game: Game,
    models: Vec<u8>,
    /// First vertex and count of each model.
    ranges: Vec<u32>,
    hud: Vec<u8>,
    hud_version: u32,
    hud_at: f64,
    packet: Vec<u8>,
    name: Vec<u8>,
    /// Numbers the platform needs each frame; see `INFO_*` in the shells.
    info: [u32; 12],
}

/// # Safety
/// `c` must be a pointer from `sb_new` that nothing else is using.
unsafe fn get<'a>(c: *mut Client) -> &'a mut Client {
    // SAFETY: promised by every caller of the interface.
    unsafe { &mut *c }
}

#[unsafe(no_mangle)]
pub extern "C" fn sb_new(seed_lo: u32, seed_hi: u32) -> *mut Client {
    let game = Game::new((seed_hi as u64) << 32 | seed_lo as u64);
    let (mut models, mut ranges) = (Vec::new(), Vec::new());
    for m in &game.models {
        ranges.extend([(models.len() / 16) as u32, m.mesh.len()]);
        models.extend(&m.mesh.bytes);
    }
    let packet = Vec::new();
    Box::into_raw(Box::new(Client {
        game,
        models,
        ranges,
        hud: Vec::new(),
        hud_version: 0,
        hud_at: 0.0,
        packet,
        name: Vec::new(),
        info: [0; 12],
    }))
}

/// Room for the platform to write a message into; give it back with `sb_release`.
#[unsafe(no_mangle)]
pub extern "C" fn sb_reserve(len: usize) -> *mut u8 {
    Box::into_raw(vec![0u8; len].into_boxed_slice()).cast()
}

/// # Safety
/// `ptr` and `len` must be exactly those of an `sb_reserve` not yet released.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_release(ptr: *mut u8, len: usize) {
    // SAFETY: as documented.
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(ptr, len)) });
}

/// # Safety
/// `c` from `sb_new`; `ptr` readable for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_text(c: *mut Client, ptr: *const u8, len: usize) {
    // SAFETY: as documented.
    let (c, b) = unsafe { (get(c), std::slice::from_raw_parts(ptr, len)) };
    if let Ok(t) = std::str::from_utf8(b) {
        c.game.text(t);
        c.hud_at = 0.0;
    }
}

/// # Safety
/// `c` from `sb_new`; `ptr` readable for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_binary(c: *mut Client, ptr: *const u8, len: usize) {
    // SAFETY: as documented.
    let (c, b) = unsafe { (get(c), std::slice::from_raw_parts(ptr, len)) };
    c.game.binary(b);
}

/// 0 watches bots, 1 plays them offline as `name`, 2 gets ready for a server's messages.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_mode(c: *mut Client, mode: u32, name: u32) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    match mode {
        0 => c.game.watch(),
        1 => c.game.solo(name as u16),
        _ => c.game.online(),
    }
    c.hud_at = 0.0;
}

/// An offline game as `name` that plays itself, the same way each time for a seed.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_demo(c: *mut Client, name: u32, seed: u32) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    c.game.demo(name as u16, seed as u64);
    c.hud_at = 0.0;
}

/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_viewport(c: *mut Client, w: f32, h: f32) {
    // SAFETY: as documented.
    unsafe { get(c) }.game.scene.view = (w, h);
}

/// Takes steering from the mouse and returns the assisted stick angle in screen radians.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_steer(c: *mut Client, dx: f32, dy: f32) -> f32 {
    // SAFETY: as documented.
    let g = &mut unsafe { get(c) }.game;
    g.pointer.yield_to_other();
    let Some(angle) = Scene::stick_angle(dx as f64, dy as f64) else { return 0.0 };
    g.want = Scene::heading(angle.cos(), angle.sin()).unwrap_or(g.want);
    angle as f32
}

/// The mouse has moved to here, in the viewport's units with y down. `pointer` decides when that steers.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_mouse(c: *mut Client, x: f32, y: f32) {
    // SAFETY: as documented.
    unsafe { get(c) }.game.pointer.moved(x, y);
}

/// Resume automatic aim until the next manual chute input.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_auto_chute(c: *mut Client) {
    // SAFETY: as documented.
    unsafe { get(c) }.game.auto_chute = true;
}

/// Turns the chute to one of its five angles, left to right.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_chute(c: *mut Client, to: i32) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    c.game.auto_chute = false;
    c.game.chute = to.clamp(0, 4) as u8;
    c.hud_at = 0.0;
}

/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_emote(c: *mut Client, e: u32) {
    // SAFETY: as documented.
    unsafe { get(c) }.game.emote(e as u8);
}

/// Moves everything on by `dt` seconds and lays out the next picture.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_frame(c: *mut Client, dt: f64) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    c.game.frame(dt);
    c.hud_at -= dt;
    if c.hud_at <= 0.0 {
        c.hud_at = 0.1;
        c.hud = hud::json(&c.game).into_bytes();
        c.hud_version += 1;
    }
    let (g, s) = (&c.game, &c.game.scene);
    c.info = [
        s.patch[0],
        s.patch[1],
        s.snow.rows.0 as u32,
        s.snow.rows.1 as u32,
        g.world_version,
        g.world.ground,
        s.mini_version,
        c.hud_version,
        (g.mode != Mode::Online || g.connected) as u32,
        g.want.to_degrees().rem_euclid(360.0) as u32,
        g.chute as u32,
        crate::mesh::NAMES.iter().position(|n| *n == "aim").unwrap_or(0) as u32,
    ];
}

/// The next message for the server, left in buffer 9. 0 when there are none.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_send(c: *mut Client) -> usize {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    if c.game.out.is_empty() {
        return 0;
    }
    c.packet = c.game.out.remove(0);
    c.packet.len()
}

/// The next sound to play, or 0.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_sound(c: *mut Client) -> u32 {
    // SAFETY: as documented.
    let s = &mut unsafe { get(c) }.game.sounds;
    if s.is_empty() { 0 } else { s.remove(0) as u32 }
}

/// Spells out a player name into buffer 14.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_name(c: *mut Client, n: u32) {
    // SAFETY: as documented.
    unsafe { get(c) }.name = snowblower_sim::names::name(n as u16).into_bytes();
}

fn buffer(c: &Client, kind: u32) -> (*const u8, usize) {
    fn of<T>(v: &[T]) -> (*const u8, usize) {
        (v.as_ptr().cast(), std::mem::size_of_val(v))
    }
    let s = &c.game.scene;
    match kind {
        0 => of(&c.info),
        1 => of(&s.uniforms),
        2 => of(&s.snow.tex),
        3 => of(&s.instances),
        4 => of(&s.batches),
        5 => of(&s.fx.out),
        6 => of(&s.marks),
        7 => of(&c.hud),
        8 => of(&s.mini),
        9 => of(&c.packet),
        10 => of(&c.models),
        11 => of(&c.ranges),
        12 => of(&c.game.world.mesh.bytes),
        13 => of(&s.levels),
        14 => of(&c.name),
        _ => (std::ptr::null(), 0),
    }
}

/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_ptr(c: *mut Client, kind: u32) -> *const u8 {
    // SAFETY: as documented.
    buffer(unsafe { get(c) }, kind).0
}

/// Bytes in a buffer.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_len(c: *mut Client, kind: u32) -> usize {
    // SAFETY: as documented.
    buffer(unsafe { get(c) }, kind).1
}

/// Restore device-local progress once at startup.
///
/// # Safety
/// `c` from `sb_new`; `ptr` readable for `len` bytes.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_restore(c: *mut Client, ptr: *const u8, len: usize) {
    if len == 0 {
        return;
    }
    // SAFETY: as documented.
    let (c, bytes) = unsafe { (get(c), std::slice::from_raw_parts(ptr, len)) };
    c.game.career.restore(bytes);
    c.hud_at = 0.0;
}

/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_skin(c: *mut Client, skin: u32) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    c.game.career.equip(skin);
    c.hud_at = 0.0;
}

/// Equip a chute style by its index in the career profile.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_strategy(c: *mut Client, index: u32) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    c.game.career.select(index);
    c.hud_at = 0.0;
}

/// Advance from the live selection, even when two taps arrive within one HUD frame.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_cycle_strategy(c: *mut Client) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
    if c.game.mode != Mode::Watch && !c.game.snap.over && c.game.you != 0 {
        c.game.career.cycle_strategy();
        c.hud_at = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use snowblower_sim::config::DT;

    #[test]
    fn stick_arrow_and_course_agree_through_a_wobbly_pass_and_a_turn() {
        // SAFETY: the test owns the client for the full sequence.
        unsafe {
            let c = sb_new(42, 0);
            sb_mode(c, 1, 0);
            sb_frame(c, DT);
            for jitter in -8..=8 {
                assert_eq!(sb_steer(c, 42.0, jitter as f32), 0.0);
                assert_eq!(get(c).game.want, 0.0);
                sb_frame(c, DT);
            }
            let diagonal = sb_steer(c, -42.0, -42.0);
            assert!((diagonal + 3.0 * std::f32::consts::FRAC_PI_4).abs() < 1e-6);
            assert_eq!(get(c).game.want, Scene::heading(-1.0, -1.0).unwrap());
            sb_steer(c, 6.0, -42.0);
            sb_frame(c, DT * 2.0);
            assert_eq!(get(c).game.want, -std::f64::consts::FRAC_PI_2);
            drop(Box::from_raw(c));
        }
    }

    #[test]
    fn quick_taps_preserve_steering_and_save_the_latest_strategy() {
        // SAFETY: The test owns the client and save for the full sequence.
        unsafe {
            let c = sb_new(42, 0);
            let save = br#"{"xp":225}"#;
            sb_restore(c, save.as_ptr(), save.len());
            sb_mode(c, 1, 0);
            sb_auto_chute(c);
            sb_frame(c, DT * 3.0);
            sb_steer(c, 0.0, -1.0);
            let want = get(c).game.want;
            sb_cycle_strategy(c);
            sb_cycle_strategy(c);
            sb_frame(c, DT);
            assert_eq!(get(c).game.want, want);
            assert!(get(c).game.auto_chute);
            let hud: serde_json::Value = serde_json::from_slice(&get(c).hud).unwrap();
            assert_eq!(hud["career"]["strategy"], "defense");
            let saved: serde_json::Value = serde_json::from_str(hud["career"]["save"].as_str().unwrap()).unwrap();
            assert_eq!(saved["strategy"], "defense");
            get(c).game.snap.over = true;
            sb_cycle_strategy(c);
            assert_eq!(get(c).game.career.strategy(), crate::career::Strategy::Defense);
            drop(Box::from_raw(c));
        }
    }

    #[test]
    fn manual_override_holds_until_release_without_changing_steering() {
        // SAFETY: This test owns the client returned by sb_new for the entire sequence.
        unsafe {
            let c = sb_new(42, 0);
            sb_mode(c, 1, 0);
            sb_viewport(c, 390.0, 844.0);
            sb_auto_chute(c);
            sb_frame(c, DT * 3.0);
            sb_steer(c, -1.0, 0.0);
            let want = get(c).game.want;
            sb_chute(c, 2);
            for _ in 0..15 {
                sb_frame(c, DT);
                assert_eq!(get(c).info[10], 2);
                assert!(!get(c).game.auto_chute);
            }
            sb_auto_chute(c);
            let mut moved = false;
            for _ in 0..15 {
                sb_frame(c, DT);
                assert_eq!(get(c).game.want, want);
                moved |= get(c).info[10] != 2;
            }
            assert!(moved);
            drop(Box::from_raw(c));
        }
    }
}
