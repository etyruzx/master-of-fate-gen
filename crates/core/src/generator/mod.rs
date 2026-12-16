//! The grammar-aware sentence generation engine.
//!
//! Layered from the bottom up:
//! - [`randomizer`]: seedable randomness behind a small surface.
//! - [`grammar`]: pure string-level grammar utilities.
//! - [`semantics`]: weighted, grammar-constrained word selection.
//! - [`composition`]: typed tokens, phrase builders, the composer's context.
//! - [`templates`]: the structural skeletons of sentences.
//! - [`engine`]: style selection, intensity steering, the public API.

pub mod composition;
pub mod engine;
pub mod grammar;
pub mod randomizer;
pub mod semantics;
pub mod templates;

pub use composition::{ComposedSentence, GrammaticalRole, Token};
pub use engine::{
    GeneratedSentence, GenerationEngine, GenerationSettings, GenerationStyle, SentenceLength,
};
pub use randomizer::FateRng;
pub use semantics::Semantics;
