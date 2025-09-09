//! # Logitech CVE library.
//! `logitech-cve` provides modules `device`, `keyboard` and `mouse`.

#![deny(
    clippy::pedantic,
    clippy::cargo,
    clippy::nursery,
    missing_docs,
    rustdoc::missing_crate_level_docs,
    unused_imports
)]

/// Core functionality.
pub mod device;
/// Keyboard-related functionality.
pub mod keyboard;
/// Mouse-related functionality.
pub mod mouse;

/// Utility functions for the Logitech CVE library.
mod util;
