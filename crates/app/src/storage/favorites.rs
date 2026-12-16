//! Favorites: the sentences the applicant refused to let go.

use anyhow::Result;
use chrono::Utc;
use rusqlite::{OptionalExtension, params};

use super::database::{SentenceRecord, Store};

impl Store {
    /// Marks (or unmarks) a sentence as favorite; returns the new state.
    pub fn toggle_favorite(&self, sentence_id: i64) -> Result<bool> {
        let already: Option<bool> = self
            .conn()
            .query_row(
                "SELECT 1 FROM favorites WHERE sentence_id = ?1",
                [sentence_id],
                |_| Ok(true),
            )
            .optional()?;
        if already == Some(true) {
            self.conn().execute(
                "DELETE FROM favorites WHERE sentence_id = ?1",
                [sentence_id],
            )?;
            Ok(false)
        } else {
            self.conn().execute(
                "INSERT INTO favorites (sentence_id, favorited_at) VALUES (?1, ?2)",
                params![sentence_id, Utc::now().to_rfc3339()],
            )?;
            Ok(true)
        }
    }

    /// Whether the sentence is held dear.
    pub fn is_favorite(&self, sentence_id: i64) -> Result<bool> {
        let held: Option<bool> = self
            .conn()
            .query_row(
                "SELECT 1 FROM favorites WHERE sentence_id = ?1",
                [sentence_id],
                |_| Ok(true),
            )
            .optional()?;
        Ok(held == Some(true))
    }

    /// Every held sentence, most recently held first.
    pub fn favorites(&self) -> Result<Vec<SentenceRecord>> {
        let mut stmt = self.conn().prepare(
            "SELECT s.id, s.text, s.style, s.template, s.intensity, s.created_at, \
                    f.sentence_id IS NOT NULL
             FROM sentences s
             JOIN favorites f ON f.sentence_id = s.id
             ORDER BY f.favorited_at DESC",
        )?;
        let records = stmt
            .query_map([], Self::row_to_record)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fate::FateIntensity;

    #[test]
    fn favorites_toggle_and_list() {
        let store = Store::open_in_memory().unwrap();
        let intensity = FateIntensity::balanced();
        store
            .record_sentence("Held.", "Gothic", "sepulchral_linger", &intensity)
            .unwrap();
        store
            .record_sentence("Released.", "Cosmic", "universe_shall_not_bend", &intensity)
            .unwrap();

        assert!(store.toggle_favorite(1).unwrap(), "first toggle marks it");
        assert!(store.is_favorite(1).unwrap());
        assert!(
            !store.toggle_favorite(1).unwrap(),
            "second toggle releases it"
        );
        assert!(!store.is_favorite(1).unwrap());

        store.toggle_favorite(2).unwrap();
        let favorites = store.favorites().unwrap();
        assert_eq!(favorites.len(), 1);
        assert_eq!(favorites[0].id, 2);
        assert!(favorites[0].favorite);
    }

    #[test]
    fn favorites_survive_a_reopen() {
        let dir = std::env::temp_dir().join(format!("mof-test-{}", std::process::id()));
        let path = dir.join("ledger.db");
        let _ = std::fs::remove_file(&path);

        {
            let store = Store::open(&path).unwrap();
            let intensity = FateIntensity::balanced();
            store
                .record_sentence("Kept.", "Poetic", "forsaken_witness", &intensity)
                .unwrap();
            store.toggle_favorite(1).unwrap();
        }
        let reopened = Store::open(&path).unwrap();
        assert!(reopened.is_favorite(1).unwrap());
        assert_eq!(reopened.history(10).unwrap()[0].text, "Kept.");

        let _ = std::fs::remove_dir_all(&dir);
    }
}
