//! Core logic for the PyDE Rust rewrite.
//!
//! Everything here is free of any GUI dependency so it can be tested on its
//! own and reused by other front ends.

pub mod agent;
pub mod ai;
pub mod analysis;
pub mod bundled;
pub mod complete;
pub mod edit;
pub mod examples;
pub mod explain;
pub mod feedback;
pub mod files;
pub mod i18n;
pub mod layout;
pub mod names;
pub mod plot;
pub mod print;
pub mod process;
pub mod python;
pub mod report;
pub mod runner;
pub mod search;
pub mod session;
pub mod settings;
pub mod syntax;
pub mod terminal;
pub mod theme;
pub mod update;
pub mod utf8;
