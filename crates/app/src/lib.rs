//! Master of Fate — desktop edition.
//!
//! The library holds the platform-bound halves (UI, ledger, dictionary
//! enrichment) and re-exports the shared engine so `main` stays thin and
//! the crate-internal paths of both editions read the same.

/// The shared generation engine, from the platform-free core crate.
pub use master_of_fate_core::{fate, generator};

pub mod app;
pub mod storage;
pub mod ui;
pub mod vocabulary;
