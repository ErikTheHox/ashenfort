//! Ashenfort. Everything here is free of windowing code, so the simulation
//! and the renderer run the same with or without a window (see `headless`).

pub mod clock;
pub mod config;
// (Films are made from the command line, `--film`: a browser never asks for one.)
pub mod film;
pub mod headless;
pub mod lenient;
pub mod peaks;
pub mod probe;
pub mod promo;
pub mod render;
pub mod rng;
pub mod save;
pub mod scene;
pub mod settings;
pub mod sim;
pub mod terrain;
// (The trailer hands its frames to ffmpeg, a program of its own: not in a browser.)
#[cfg(not(target_arch = "wasm32"))]
pub mod trailer;
pub mod time;
pub mod ui;
pub mod world;
