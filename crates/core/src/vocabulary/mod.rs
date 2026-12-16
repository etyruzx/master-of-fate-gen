//! Vocabulary types, the curated offline lexicon, and semantic relationships.
//!
//! Pure data and in-memory selection logic only — the desktop edition layers
//! SQLite persistence and dictionary-API enrichment on top of these types in
//! its own crate.

pub mod categories;
mod curated;
pub mod database;
pub mod semantic_graph;
pub mod synonyms;

pub use categories::{PartOfSpeech, SemanticCategory};
pub use database::VocabularyDatabase;

use serde::{Deserialize, Serialize};

/// A vocabulary entry with the metadata needed for grammatical selection.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VocabularyEntry {
    pub word: String,
    pub part_of_speech: PartOfSpeech,
    pub definition: String,
    pub semantic_category: SemanticCategory,
    pub synonyms: Vec<String>,
    pub antonyms: Vec<String>,
    pub connotation: Connotation,
    pub complexity: ComplexityLevel,
    pub example_usage: Option<String>,
    pub grammatical_metadata: GrammaticalMetadata,
    pub source: VocabularySource,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Connotation {
    Positive,
    Negative,
    Neutral,
    Melancholic,
    Ominous,
    Sublime,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum ComplexityLevel {
    Simple = 1,
    Moderate = 2,
    Sophisticated = 3,
    Arcane = 4,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VocabularySource {
    Local,
    DictionaryApi,
    UserAdded,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GrammaticalMetadata {
    pub is_countable: bool,
    pub is_abstract: bool,
    pub typical_determiners: Vec<String>,
    pub common_prepositions: Vec<String>,
    pub verb_transitivity: Option<VerbTransitivity>,
    pub noun_gender: Option<NounGender>,
    pub plural_form: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum VerbTransitivity {
    Transitive,
    Intransitive,
    Both,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum NounGender {
    Masculine,
    Feminine,
    Neuter,
}

/// Common interface for local and enriched vocabulary sources.
pub trait VocabularyProvider: Send + Sync {
    fn get_entry(&self, word: &str) -> Option<VocabularyEntry>;
    fn search(&self, query: &str, limit: usize) -> Vec<VocabularyEntry>;
    fn get_random(
        &self,
        category: Option<SemanticCategory>,
        pos: Option<PartOfSpeech>,
    ) -> Option<VocabularyEntry>;
}
