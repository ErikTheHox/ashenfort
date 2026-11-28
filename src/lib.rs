//! Ashenfort. Everything here is free of windowing code, so the simulation
//! and the renderer run the same with or without a window (see `headless`).

pub mod clock;
pub mod config;
pub mod headless;
pub mod lenient;
pub mod peaks;
pub mod promo;
pub mod render;
pub mod rng;
pub mod save;
pub mod scene;
pub mod settings;
pub mod sim;
pub mod terrain;
pub mod time;
pub mod ui;
pub mod world;
