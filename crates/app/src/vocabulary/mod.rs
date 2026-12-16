//! Dictionary enrichment and caching for the desktop edition.
//!
//! The vocabulary *types*, the curated lexicon, and the in-memory
//! selection database live in the shared core; this module layers the
//! network oracle (dictionary API) and the local disk cache on top.

pub mod cache;
pub mod dictionary_api;

pub use master_of_fate_core::vocabulary::*;
