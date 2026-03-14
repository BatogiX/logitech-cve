#![deny(
    clippy::all,
    clippy::pedantic,
    clippy::nursery,
    clippy::cargo,
    missing_docs,
    rustdoc::missing_crate_level_docs,
    unused_imports,
    clippy::missing_inline_in_public_items
)]

//! # Logitech CVE library.
//! `logitech-cve` provides modules `device`, `keyboard` and `mouse`.

/// Core functionality.
pub mod device;
/// Keyboard-related functionality.
pub mod keyboard;
/// Mouse-related functionality.
pub mod mouse;

/// Utility functions for the Logitech CVE library.
mod util;
