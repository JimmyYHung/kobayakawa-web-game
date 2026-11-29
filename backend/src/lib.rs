#![allow(dead_code, unused_variables, unused_mut)]
//! Shared backend for the Kobayakawa web game.
//!
//! Layout:
//! - [`core`]: shared infrastructure (config, health, error, websocket hub).
//! - [`games::kobayakawa`]: the Kobayakawa game module (domain, services,
//!   repositories, HTTP/WS routes).
//!
//! The crate root re-exports the Kobayakawa module's submodules (`domain`,
//! `services`, `repositories`, `routes`, `ws`) so existing `crate::…` paths and
//! integration tests keep resolving unchanged.

pub mod core;

pub mod games {
    pub mod kobayakawa;
}

// --- Crate-root aliases preserving the historical module layout -----------
pub use core::config;
pub use core::error;
pub use core::health;
pub use core::ws;

pub use games::kobayakawa::{domain, repositories, routes, services};
