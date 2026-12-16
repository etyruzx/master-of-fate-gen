//! Sentence history: every utterance, remembered in order.

use anyhow::Result;
use rusqlite::params;

use super::database::{SentenceRecord, Store};
use crate::fate::FateIntensity;

impl Store {
    /// Inscribes a sentence into the ledger and returns its row id.
    pub fn record_sentence(
        &self,
        text: &str,
        style: &str,
        template: &str,
        intensity: &FateIntensity,
    ) -> Result<i64> {
        let created_at = chrono::Utc::now().to_rfc3339();
        self.conn().execute(
            "INSERT INTO sentences (text, style, template, intensity, created_at)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![
                text,
                style,
                template,
                serde_json::to_string(intensity)?,
                created_at
            ],
        )?;
        Ok(self.conn().last_insert_rowid())
    }

    /// The most recent `limit` utterances, newest first.
    pub fn history(&self, limit: usize) -> Result<Vec<SentenceRecord>> {
        let mut stmt = self.conn().prepare(
            "SELECT s.id, s.text, s.style, s.template, s.intensity, s.created_at, \
                    f.sentence_id IS NOT NULL
             FROM sentences s
             LEFT JOIN favorites f ON f.sentence_id = s.id
             ORDER BY s.created_at DESC, s.id DESC
             LIMIT ?1",
        )?;
        let records = stmt
            .query_map(params![limit as i64], Self::row_to_record)?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(records)
    }

    /// Forgets every utterance — favorites included, for they share the
    /// ledger. Returns how many sentences were lost to the void.
    pub fn clear_history(&self) -> Result<usize> {
        let count = self.conn().execute("DELETE FROM sentences", [])?;
        Ok(count)
    }

    /// How many sentences the ledger holds.
    pub fn sentence_count(&self) -> Result<usize> {
        let count: i64 = self
            .conn()
            .query_row("SELECT COUNT(*) FROM sentences", [], |row| row.get(0))?;
        Ok(count as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample() -> Store {
        Store::open_in_memory().expect("in-memory ledger")
    }

    #[test]
    fn records_are_returned_newest_first() {
        let store = sample();
        let intensity = FateIntensity::balanced();
        let first = store
            .record_sentence("The first fate.", "Gothic", "even_obstinate", &intensity)
            .unwrap();
        std::thread::sleep(std::time::Duration::from_millis(5));
        store
            .record_sentence("The second fate.", "Cosmic", "beneath_heavens", &intensity)
            .unwrap();

        let history = store.history(10).unwrap();
        assert_eq!(history.len(), 2);
        assert_eq!(history[0].text, "The second fate.");
        assert_eq!(history[1].id, first);
        assert!(!history[0].favorite);
    }

    #[test]
    fn history_respects_the_limit() {
        let store = sample();
        let intensity = FateIntensity::balanced();
        for i in 0..7 {
            store
                .record_sentence(
                    &format!("Fate {i}."),
                    "Poetic",
                    "dissolves_like",
                    &intensity,
                )
                .unwrap();
        }
        assert_eq!(store.history(3).unwrap().len(), 3);
        assert_eq!(store.sentence_count().unwrap(), 7);
    }

    #[test]
    fn clear_history_forgets_everything() {
        let store = sample();
        let intensity = FateIntensity::balanced();
        store
            .record_sentence("Doomed.", "Fatalistic", "written_before", &intensity)
            .unwrap();
        store.toggle_favorite(1).unwrap();
        assert_eq!(store.clear_history().unwrap(), 1);
        assert_eq!(store.sentence_count().unwrap(), 0);
        assert!(store.favorites().unwrap().is_empty());
    }
}
