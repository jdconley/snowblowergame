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

/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_viewport(c: *mut Client, w: f32, h: f32) {
    // SAFETY: as documented.
    unsafe { get(c) }.game.scene.view = (w, h);
}

/// Heads in a direction on the screen, y down.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_steer(c: *mut Client, dx: f32, dy: f32) {
    // SAFETY: as documented.
    let g = &mut unsafe { get(c) }.game;
    if let Some(h) = Scene::heading(dx as f64, dy as f64) {
        g.want = h;
    }
}

/// Heads for a point on the screen, 0..1 with y down.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_point(c: *mut Client, sx: f32, sy: f32) {
    // SAFETY: as documented.
    let g = &mut unsafe { get(c) }.game;
    let (x, y) = g.scene.ground(sx, sy);
    let b = g.own_pose();
    let (dx, dy) = (x - b.x, y - b.y);
    if dx.hypot(dy) > 0.7 {
        g.want = dy.atan2(dx);
    }
}

/// Turns the chute to one of its five angles, left to right.
///
/// # Safety
/// `c` from `sb_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sb_chute(c: *mut Client, to: i32) {
    // SAFETY: as documented.
    let c = unsafe { get(c) };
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
