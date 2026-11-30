//! tarmilian — make your shell prompt and system info follow your desktop palette.
//!
//! The library is intentionally small and synchronous: providers parse a
//! palette, the template engine renders it, and the install layer owns the
//! filesystem side effects.

pub mod apps;
pub mod cli;
pub mod clock;
pub mod config;
pub mod hook;
pub mod install;
pub mod log;
pub mod palette;
pub mod paths;
pub mod runner;
pub mod status;
pub mod template;
pub mod update;
pub mod watch;
