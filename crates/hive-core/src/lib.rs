//! Hive core: everything the desktop app does that is not drawing.
//!
//! Project scaffolding, runtime management, Docker, tunnels, process
//! supervision and persistent storage. Pure Rust, no GUI framework: the Rune
//! front-end (`hive`) calls into this crate.

pub mod core;
pub mod events;
pub mod modules;
pub mod service;
pub mod types;
