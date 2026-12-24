//! Everything a Snowblower client does apart from touching the platform: it reads the server's messages,
//! predicts its own machine, smooths the snow and everyone else, flies the camera, and lays out
//! GPU-ready buffers and the HUD's state. The web client (WASM) and the iOS app (a static library) feed
//! it bytes, input and frame times through `ffi`, and draw what it hands back.

mod assist;
pub mod career;
pub mod fx;
pub mod game;
pub mod hud;
pub mod math;
pub mod mesh;
pub mod net;
pub mod pointer;
pub mod pot;
pub mod scene;
pub mod snow;

#[allow(unsafe_code)]
mod ffi;
