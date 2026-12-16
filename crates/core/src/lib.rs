//! Master of Fate core — the platform-free generation engine.
//!
//! Everything here is shared by both editions: the desktop application
//! (`crates/app`) and the website (`crates/web`, compiled to wasm). The
//! crate holds the fate-dimension machinery, the sentence generator, and
//! the curated lexicon; it knows nothing about windows, sockets, or files.

pub mod fate;
pub mod generator;
pub mod vocabulary;
