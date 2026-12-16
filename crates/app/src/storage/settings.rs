//! Preferences: the applicant's standing wishes, kept as JSON key-values.

use anyhow::Result;
use rusqlite::{OptionalExtension, params};
use serde::{Serialize, de::DeserializeOwned};

use super::database::Store;

impl Store {
    /// Saves a preference under `key`, replacing any prior wish.
    pub fn save_setting<T: Serialize>(&self, key: &str, value: &T) -> Result<()> {
        self.conn().execute(
            "INSERT INTO settings (key, value) VALUES (?1, ?2)
             ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, serde_json::to_string(value)?],
        )?;
        Ok(())
    }

    /// Loads a preference; `None` when the applicant has never spoken.
    pub fn load_setting<T: DeserializeOwned>(&self, key: &str) -> Result<Option<T>> {
        let value: Option<String> = self
            .conn()
            .query_row("SELECT value FROM settings WHERE key = ?1", [key], |row| {
                row.get(0)
            })
            .optional()?;
        match value {
            Some(json) => Ok(serde_json::from_str(&json)?),
            None => Ok(None),
        }
    }
}

/// The keys under which standing preferences are kept.
pub mod keys {
    /// The fate-intensity profile, as [`crate::fate::FateIntensity`].
    pub const INTENSITY: &str = "intensity";
    /// The pinned generation style, as `Option<GenerationStyle>`.
    pub const STYLE: &str = "style";
    /// The generation settings, as [`crate::generator::GenerationSettings`].
    pub const GENERATION: &str = "generation";
    /// The words banished from generation, as `Vec<String>`.
    pub const EXCLUDED: &str = "excluded";
    /// Words the oracle admitted to the lexicon, as `Vec<VocabularyEntry>`.
    pub const ENRICHED: &str = "enriched";
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fate::FateIntensity;

    #[test]
    fn settings_round_trip_and_overwrite() {
        let store = Store::open_in_memory().unwrap();

        assert!(
            store
                .load_setting::<FateIntensity>(keys::INTENSITY)
                .unwrap()
                .is_none(),
            "nothing saved means nothing loaded"
        );

        store
            .save_setting(keys::INTENSITY, &FateIntensity::desolation())
            .unwrap();
        let loaded = store
            .load_setting::<FateIntensity>(keys::INTENSITY)
            .unwrap()
            .expect("saved value loads");
        assert_eq!(loaded, FateIntensity::desolation());

        store
            .save_setting(keys::INTENSITY, &FateIntensity::struggle())
            .unwrap();
        let reloaded = store
            .load_setting::<FateIntensity>(keys::INTENSITY)
            .unwrap()
            .unwrap();
        assert_eq!(reloaded, FateIntensity::struggle());
    }

    #[test]
    fn option_settings_store_none_distinctly() {
        let store = Store::open_in_memory().unwrap();
        store
            .save_setting(keys::STYLE, &Option::<String>::None)
            .unwrap();
        assert_eq!(
            store.load_setting::<Option<String>>(keys::STYLE).unwrap(),
            None
        );

        store
            .save_setting(keys::STYLE, &Some("Gothic".to_string()))
            .unwrap();
        assert_eq!(
            store.load_setting::<Option<String>>(keys::STYLE).unwrap(),
            Some(Some("Gothic".to_string()))
        );
    }
}
