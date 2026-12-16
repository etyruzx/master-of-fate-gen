use crate::vocabulary::{
    ComplexityLevel, Connotation, GrammaticalMetadata, PartOfSpeech, SemanticCategory,
    VerbTransitivity, VocabularyEntry, VocabularySource,
};
use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Cached dictionary API response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CachedDictionaryEntry {
    pub word: String,
    pub definitions: Vec<DictionaryDefinition>,
    pub phonetics: Vec<Phonetic>,
    pub cached_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DictionaryDefinition {
    pub definition: String,
    pub part_of_speech: String,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
    pub example: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Phonetic {
    pub text: Option<String>,
    pub audio: Option<String>,
}

/// Vocabulary cache with persistent storage
pub struct VocabularyCache {
    cache: Arc<RwLock<HashMap<String, CachedDictionaryEntry>>>,
    cache_path: PathBuf,
    max_age_days: u64,
}

impl VocabularyCache {
    pub async fn new(cache_dir: PathBuf, max_age_days: u64) -> Result<Self> {
        tokio::fs::create_dir_all(&cache_dir).await?;
        let cache_path = cache_dir.join("dictionary_cache.json");

        let cache = if cache_path.exists() {
            let data = tokio::fs::read_to_string(&cache_path).await?;
            serde_json::from_str(&data).unwrap_or_default()
        } else {
            HashMap::new()
        };

        Ok(Self {
            cache: Arc::new(RwLock::new(cache)),
            cache_path,
            max_age_days,
        })
    }

    pub async fn get(&self, word: &str) -> Option<CachedDictionaryEntry> {
        let cache = self.cache.read().await;
        cache.get(&word.to_lowercase()).cloned()
    }

    pub async fn insert(&self, entry: CachedDictionaryEntry) -> Result<()> {
        let mut cache = self.cache.write().await;
        cache.insert(entry.word.to_lowercase(), entry);
        self.persist(&cache).await
    }

    pub async fn cleanup_expired(&self) -> Result<usize> {
        let mut cache = self.cache.write().await;
        let now = Utc::now();
        let initial_len = cache.len();

        cache.retain(|_, entry| {
            let age = now.signed_duration_since(entry.cached_at);
            age.num_days() < self.max_age_days as i64
        });

        let removed = initial_len - cache.len();
        if removed > 0 {
            self.persist(&cache).await?;
        }
        Ok(removed)
    }

    async fn persist(&self, cache: &HashMap<String, CachedDictionaryEntry>) -> Result<()> {
        let data = serde_json::to_string_pretty(cache)?;
        tokio::fs::write(&self.cache_path, data).await?;
        Ok(())
    }

    pub async fn stats(&self) -> CacheStats {
        let cache = self.cache.read().await;
        CacheStats {
            entries: cache.len(),
            oldest_entry: cache.values().map(|e| e.cached_at).min(),
            newest_entry: cache.values().map(|e| e.cached_at).max(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CacheStats {
    pub entries: usize,
    pub oldest_entry: Option<DateTime<Utc>>,
    pub newest_entry: Option<DateTime<Utc>>,
}

/// Convert dictionary API response to vocabulary entry
pub fn dictionary_to_vocabulary(
    cached: &CachedDictionaryEntry,
    category: SemanticCategory,
) -> Option<VocabularyEntry> {
    if cached.definitions.is_empty() {
        return None;
    }

    let def = &cached.definitions[0];
    let pos = match def.part_of_speech.as_str() {
        "noun" => PartOfSpeech::Noun,
        "verb" => PartOfSpeech::Verb,
        "adjective" => PartOfSpeech::Adjective,
        "adverb" => PartOfSpeech::Adverb,
        "pronoun" => PartOfSpeech::Pronoun,
        "preposition" => PartOfSpeech::Preposition,
        "conjunction" => PartOfSpeech::Conjunction,
        "interjection" => PartOfSpeech::Interjection,
        "article" => PartOfSpeech::Article,
        "determiner" => PartOfSpeech::Determiner,
        _ => PartOfSpeech::Noun,
    };

    // Determine connotation based on category
    let connotation = match category {
        SemanticCategory::Gothic | SemanticCategory::Emotion => Connotation::Melancholic,
        SemanticCategory::Fate | SemanticCategory::Cosmic => Connotation::Sublime,
        SemanticCategory::Helplessness | SemanticCategory::Resistance => Connotation::Ominous,
        _ => Connotation::Neutral,
    };

    // Estimate complexity from word length and definition complexity
    let complexity = estimate_complexity(&cached.word, &def.definition);

    Some(VocabularyEntry {
        word: cached.word.clone(),
        part_of_speech: pos,
        definition: def.definition.clone(),
        semantic_category: category,
        synonyms: def.synonyms.clone(),
        antonyms: def.antonyms.clone(),
        connotation,
        complexity,
        example_usage: def.example.clone(),
        grammatical_metadata: GrammaticalMetadata {
            is_countable: matches!(pos, PartOfSpeech::Noun),
            is_abstract: matches!(
                category,
                SemanticCategory::Fate | SemanticCategory::Philosophy | SemanticCategory::Time
            ),
            typical_determiners: vec!["the".to_string(), "a".to_string(), "an".to_string()],
            common_prepositions: vec![
                "of".to_string(),
                "to".to_string(),
                "from".to_string(),
                "against".to_string(),
            ],
            verb_transitivity: if pos == PartOfSpeech::Verb {
                Some(VerbTransitivity::Both)
            } else {
                None
            },
            noun_gender: None,
            plural_form: None,
        },
        source: VocabularySource::DictionaryApi,
    })
}

fn estimate_complexity(word: &str, definition: &str) -> ComplexityLevel {
    let word_len = word.len();
    let def_len = definition.len();
    let syllable_estimate = word.chars().filter(|c| "aeiou".contains(*c)).count().max(1);

    let score = word_len + def_len / 20 + syllable_estimate * 2;

    if score > 40 {
        ComplexityLevel::Arcane
    } else if score > 25 {
        ComplexityLevel::Sophisticated
    } else if score > 15 {
        ComplexityLevel::Moderate
    } else {
        ComplexityLevel::Simple
    }
}
