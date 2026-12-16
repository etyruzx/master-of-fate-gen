//! Semantic categories and parts of speech for vocabulary organization

use serde::{Deserialize, Serialize};
use std::fmt;

/// Semantic categories for philosophical vocabulary
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SemanticCategory {
    // Core philosophical concepts
    Fate,
    Helplessness,
    Authority,
    Existence,
    Time,
    Philosophy,
    Emotion,
    Cosmic,
    Gothic,
    Resistance,

    // Grammatical/functional categories
    Subject,
    Predicate,
    Object,
    Conjunction,
    Preposition,
    Article,
    Modifier,
    ClauseStarter,
}

impl SemanticCategory {
    pub fn all() -> &'static [SemanticCategory] {
        &[
            SemanticCategory::Fate,
            SemanticCategory::Helplessness,
            SemanticCategory::Authority,
            SemanticCategory::Existence,
            SemanticCategory::Time,
            SemanticCategory::Philosophy,
            SemanticCategory::Emotion,
            SemanticCategory::Cosmic,
            SemanticCategory::Gothic,
            SemanticCategory::Resistance,
        ]
    }

    pub fn thematic_categories() -> &'static [SemanticCategory] {
        &[
            SemanticCategory::Fate,
            SemanticCategory::Helplessness,
            SemanticCategory::Authority,
            SemanticCategory::Existence,
            SemanticCategory::Time,
            SemanticCategory::Philosophy,
            SemanticCategory::Emotion,
            SemanticCategory::Cosmic,
            SemanticCategory::Gothic,
            SemanticCategory::Resistance,
        ]
    }

    pub fn functional_categories() -> &'static [SemanticCategory] {
        &[
            SemanticCategory::Subject,
            SemanticCategory::Predicate,
            SemanticCategory::Object,
            SemanticCategory::Conjunction,
            SemanticCategory::Preposition,
            SemanticCategory::Article,
            SemanticCategory::Modifier,
            SemanticCategory::ClauseStarter,
        ]
    }

    pub fn is_thematic(&self) -> bool {
        Self::thematic_categories().contains(self)
    }

    pub fn is_functional(&self) -> bool {
        Self::functional_categories().contains(self)
    }
}

impl fmt::Display for SemanticCategory {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            SemanticCategory::Fate => "Fate",
            SemanticCategory::Helplessness => "Helplessness",
            SemanticCategory::Authority => "Authority",
            SemanticCategory::Existence => "Existence",
            SemanticCategory::Time => "Time",
            SemanticCategory::Philosophy => "Philosophy",
            SemanticCategory::Emotion => "Emotion",
            SemanticCategory::Cosmic => "Cosmic",
            SemanticCategory::Gothic => "Gothic",
            SemanticCategory::Resistance => "Resistance",
            SemanticCategory::Subject => "Subject",
            SemanticCategory::Predicate => "Predicate",
            SemanticCategory::Object => "Object",
            SemanticCategory::Conjunction => "Conjunction",
            SemanticCategory::Preposition => "Preposition",
            SemanticCategory::Article => "Article",
            SemanticCategory::Modifier => "Modifier",
            SemanticCategory::ClauseStarter => "ClauseStarter",
        };
        write!(f, "{}", s)
    }
}

/// Part of speech for grammatical correctness
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum PartOfSpeech {
    Noun,
    Verb,
    Adjective,
    Adverb,
    Pronoun,
    Preposition,
    Conjunction,
    Interjection,
    Article,
    Determiner,
    ProperNoun,
}

impl PartOfSpeech {
    pub fn all() -> &'static [PartOfSpeech] {
        &[
            PartOfSpeech::Noun,
            PartOfSpeech::Verb,
            PartOfSpeech::Adjective,
            PartOfSpeech::Adverb,
            PartOfSpeech::Pronoun,
            PartOfSpeech::Preposition,
            PartOfSpeech::Conjunction,
            PartOfSpeech::Interjection,
            PartOfSpeech::Article,
            PartOfSpeech::Determiner,
            PartOfSpeech::ProperNoun,
        ]
    }

    pub fn is_content_word(&self) -> bool {
        matches!(
            self,
            PartOfSpeech::Noun
                | PartOfSpeech::Verb
                | PartOfSpeech::Adjective
                | PartOfSpeech::Adverb
        )
    }

    pub fn is_function_word(&self) -> bool {
        !self.is_content_word()
    }
}

impl fmt::Display for PartOfSpeech {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let s = match self {
            PartOfSpeech::Noun => "Noun",
            PartOfSpeech::Verb => "Verb",
            PartOfSpeech::Adjective => "Adjective",
            PartOfSpeech::Adverb => "Adverb",
            PartOfSpeech::Pronoun => "Pronoun",
            PartOfSpeech::Preposition => "Preposition",
            PartOfSpeech::Conjunction => "Conjunction",
            PartOfSpeech::Interjection => "Interjection",
            PartOfSpeech::Article => "Article",
            PartOfSpeech::Determiner => "Determiner",
            PartOfSpeech::ProperNoun => "ProperNoun",
        };
        write!(f, "{}", s)
    }
}

/// Grammatical number
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Number {
    Singular,
    Plural,
}

/// Grammatical person
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Person {
    First,
    Second,
    Third,
}

/// Grammatical tense
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tense {
    Present,
    Past,
    Future,
    Perfect,
    Progressive,
}

/// Grammatical mood
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mood {
    Indicative,
    Subjunctive,
    Imperative,
    Conditional,
}

/// Grammatical voice
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Voice {
    Active,
    Passive,
}

/// Complete grammatical features for agreement
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GrammaticalFeatures {
    pub number: Number,
    pub person: Person,
    pub tense: Tense,
    pub mood: Mood,
    pub voice: Voice,
}

impl Default for GrammaticalFeatures {
    fn default() -> Self {
        Self {
            number: Number::Singular,
            person: Person::First,
            tense: Tense::Present,
            mood: Mood::Indicative,
            voice: Voice::Active,
        }
    }
}
