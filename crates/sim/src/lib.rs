//! Snowblower's rules: the maps, the snow, the machines and the bots. No clock, no network and no
//! platform code, so the same crate runs in the game server (Cloudflare Workers), in the web client
//! (WASM) and in the iOS app, and a round can be replayed from its seed.

pub mod arena;
pub mod bots;
pub mod config;
pub mod drive;
pub mod maps;
pub mod names;
pub mod rng;
pub mod wire;
pub mod world;
