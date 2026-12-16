//! The ledger: persistent memory for sentences, favorites, and preferences.
//!
//! SQLite via `rusqlite` (bundled), fully decoupled from GPUI — the store
//! is a plain library type. The UI calls it directly for the microsecond-
//! scale single-row reads and writes this ledger performs; heavier work
//! (bulk exports, future analysis) should move onto the background
//! executor before it grows.

pub mod database;
pub mod export;
pub mod favorites;
pub mod history;
pub mod settings;

pub use database::{SentenceRecord, Store};
pub use export::{export_filename, export_markdown, export_text};
pub use settings::keys;
