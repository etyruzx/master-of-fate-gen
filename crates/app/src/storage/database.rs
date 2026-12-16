//! The SQLite connection, schema, and the record type everything reads.

use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

use crate::fate::FateIntensity;

/// One inscribed sentence as it rests in the ledger.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SentenceRecord {
    pub id: i64,
    pub text: String,
    pub style: String,
    pub template: String,
    /// The fate profile under which it was composed, as JSON.
    pub intensity: FateIntensity,
    /// RFC 3339 timestamp of when it was uttered.
    pub created_at: String,
    pub favorite: bool,
}

/// The SQLite-backed ledger of everything the applicant has uttered,
/// held dear, and preferred.
pub struct Store {
    conn: Connection,
}

const SCHEMA: &str = "
CREATE TABLE IF NOT EXISTS sentences (
    id          INTEGER PRIMARY KEY AUTOINCREMENT,
    text        TEXT NOT NULL,
    style       TEXT NOT NULL,
    template    TEXT NOT NULL,
    intensity   TEXT NOT NULL,
    created_at  TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS favorites (
    sentence_id  INTEGER PRIMARY KEY
                 REFERENCES sentences(id) ON DELETE CASCADE,
    favorited_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS settings (
    key   TEXT PRIMARY KEY,
    value TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_sentences_created ON sentences(created_at DESC);
";

impl Store {
    /// Opens (creating if needed) the ledger at `path`.
    pub fn open(path: &Path) -> Result<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("creating ledger directory {}", parent.display()))?;
        }
        let conn = Connection::open(path)
            .with_context(|| format!("opening ledger at {}", path.display()))?;
        Self::initialize(conn)
    }

    /// An ephemeral ledger for tests.
    pub fn open_in_memory() -> Result<Self> {
        Self::initialize(Connection::open_in_memory()?)
    }

    fn initialize(conn: Connection) -> Result<Self> {
        let conn = conn;
        conn.pragma_update(None, "journal_mode", "WAL")?;
        conn.pragma_update(None, "synchronous", "NORMAL")?;
        conn.pragma_update(None, "foreign_keys", "ON")?;
        conn.execute_batch(SCHEMA)?;
        Ok(Self { conn })
    }

    /// The default resting place of the ledger: `%APPDATA%\master-of-fate`
    /// on Windows, `./data/` elsewhere.
    pub fn default_path() -> PathBuf {
        match std::env::var("APPDATA") {
            Ok(base) if !base.is_empty() => {
                Path::new(&base).join("master-of-fate").join("ledger.db")
            }
            _ => PathBuf::from("data").join("ledger.db"),
        }
    }

    pub(crate) fn conn(&self) -> &Connection {
        &self.conn
    }

    /// Maps one row of `RECORD_COLUMNS` (aliased to `s`/`f`) to a record.
    pub(crate) fn row_to_record(row: &rusqlite::Row<'_>) -> rusqlite::Result<SentenceRecord> {
        let intensity_json: String = row.get(4)?;
        let intensity =
            serde_json::from_str(&intensity_json).unwrap_or_else(|_| FateIntensity::balanced());
        Ok(SentenceRecord {
            id: row.get(0)?,
            text: row.get(1)?,
            style: row.get(2)?,
            template: row.get(3)?,
            intensity,
            created_at: row.get(5)?,
            favorite: row.get::<_, bool>(6)?,
        })
    }
}
