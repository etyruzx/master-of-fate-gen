//! The compositional core: typed sentence tokens, phrase builders, and
//! the context through which templates reach the semantics layer.
//!
//! Templates never assemble raw strings; they emit [`Token`]s with
//! grammatical roles so every generated sentence carries a full analysis
//! alongside its text.

use crate::fate::{FateDimension, FateIntensity, SemanticWeights};
use crate::vocabulary::{PartOfSpeech, SemanticCategory};

use super::engine::{GenerationSettings, GenerationStyle};
use super::grammar::{assemble_sentence, indefinite_article};
use super::randomizer::FateRng;
use super::semantics::Semantics;

/// The grammatical role a token plays in the finished sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrammaticalRole {
    Subject,
    Verb,
    Object,
    Modifier,
    Adverbial,
    Determiner,
    Preposition,
    Conjunction,
    ClauseMarker,
    Punctuation,
}

impl GrammaticalRole {
    pub fn name(self) -> &'static str {
        match self {
            GrammaticalRole::Subject => "Subject",
            GrammaticalRole::Verb => "Verb",
            GrammaticalRole::Object => "Object",
            GrammaticalRole::Modifier => "Modifier",
            GrammaticalRole::Adverbial => "Adverbial",
            GrammaticalRole::Determiner => "Determiner",
            GrammaticalRole::Preposition => "Preposition",
            GrammaticalRole::Conjunction => "Conjunction",
            GrammaticalRole::ClauseMarker => "Clause marker",
            GrammaticalRole::Punctuation => "Punctuation",
        }
    }
}

/// One word (or fixed fragment) of a composed sentence.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Token {
    pub text: String,
    pub role: GrammaticalRole,
    /// Emphasized tokens are philosophical terminology; the UI may
    /// highlight them.
    pub emphasized: bool,
}

impl Token {
    pub fn new(text: impl Into<String>, role: GrammaticalRole) -> Self {
        Self {
            text: text.into(),
            role,
            emphasized: false,
        }
    }

    /// A token drawn from the vocabulary database: emphasized by default.
    pub fn emphasized(text: impl Into<String>, role: GrammaticalRole) -> Self {
        Self {
            text: text.into(),
            role,
            emphasized: true,
        }
    }
}

/// A finished sentence: its tokens, its text, and the provenance of its
/// composition.
#[derive(Debug, Clone)]
pub struct ComposedSentence {
    tokens: Vec<Token>,
    text: String,
    pub style: GenerationStyle,
    pub template_name: &'static str,
    pub intensity: FateIntensity,
}

impl ComposedSentence {
    /// Assembles a sentence from tokens, computing the display text.
    pub fn new(
        tokens: Vec<Token>,
        style: GenerationStyle,
        template_name: &'static str,
        intensity: FateIntensity,
    ) -> Self {
        let fragments: Vec<String> = tokens.iter().map(|token| token.text.clone()).collect();
        let text = normalize(assemble_sentence(&fragments));
        Self {
            tokens,
            text,
            style,
            template_name,
            intensity,
        }
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn tokens(&self) -> &[Token] {
        &self.tokens
    }

    /// The emphasized words, in order (for selective highlighting).
    pub fn emphasized_words(&self) -> Vec<&str> {
        self.tokens
            .iter()
            .filter(|token| token.emphasized)
            .map(|token| token.text.as_str())
            .collect()
    }
}

/// Removes spaces before punctuation and collapses doubled spaces.
fn normalize(text: String) -> String {
    let mut cleaned = String::with_capacity(text.len());
    let mut previous_space = false;
    for ch in text.chars() {
        let is_punct = matches!(ch, ',' | ';' | ':' | '.' | '!' | '?');
        if previous_space && is_punct {
            cleaned.pop();
        }
        let current_space = ch == ' ';
        if !(current_space && previous_space) {
            cleaned.push(ch);
        }
        previous_space = current_space;
    }
    cleaned
}

/// Everything a template needs to fill its slots.
pub struct CompositionContext<'a> {
    pub semantics: &'a Semantics,
    pub intensity: &'a FateIntensity,
    pub settings: &'a GenerationSettings,
    pub rng: &'a mut FateRng,
}

impl CompositionContext<'_> {
    pub fn weights(&self) -> &SemanticWeights {
        self.semantics.weights()
    }

    pub fn level(&self, dimension: FateDimension) -> f32 {
        self.intensity.level(dimension)
    }

    /// True when a metaphorical flourish should be attempted.
    pub fn metaphor_chance(&mut self) -> bool {
        self.rng.chance(self.settings.metaphorical_intensity * 0.5)
    }
}

/// Which article introduces a noun phrase.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ArticleKind {
    Indefinite,
    Definite,
}

/// Fixed fallbacks so composition remains total even against an emptied
/// database.
const FALLBACK_NOUNS: &[&str] = &["fate", "destiny", "silence", "eternity", "abyss"];
const FALLBACK_ADJECTIVES: &[&str] = &["inevitable", "indifferent", "forsaken", "merciless"];

/// Chooses a fallback word the user has not banished. Exile is honored
/// even here — yet composition remains total: should every fallback and
/// every database word be banished, the first candidate speaks
/// regardless, for silence is not among the hall's options.
fn fallback_word(ctx: &mut CompositionContext, candidates: &[&str]) -> String {
    let unexcluded: Vec<&str> = candidates
        .iter()
        .copied()
        .filter(|word| !ctx.semantics.database().is_excluded(word))
        .collect();
    if !unexcluded.is_empty() {
        return ctx.rng.choose_str(&unexcluded).to_string();
    }
    let from_database: Vec<String> = ctx
        .semantics
        .database()
        .all_words()
        .into_iter()
        .map(|entry| entry.word.clone())
        .collect();
    if !from_database.is_empty() {
        let borrowed: Vec<&str> = from_database.iter().map(String::as_str).collect();
        return ctx.rng.choose_str(&borrowed).to_string();
    }
    candidates[0].to_string()
}

/// Every fallback word, visible to tests so the engine's complexity test
/// can exempt them from the vocabulary complexity cap.
#[cfg(test)]
pub(crate) const FALLBACK_WORDS: &[&str] = &[
    "fate",
    "destiny",
    "silence",
    "eternity",
    "abyss",
    "inevitable",
    "indifferent",
    "forsaken",
    "merciless",
];

/// A helper library of phrase builders shared by all templates.
pub struct Phrase;

impl Phrase {
    pub fn fixed(text: &'static str, role: GrammaticalRole) -> Token {
        Token::new(text, role)
    }

    /// The first-person pronoun.
    pub fn i() -> Token {
        Token::new("I", GrammaticalRole::Subject)
    }

    pub fn my() -> Token {
        Token::new("my", GrammaticalRole::Determiner)
    }

    pub fn verb(text: &'static str) -> Token {
        Token::new(text, GrammaticalRole::Verb)
    }

    pub fn adverb(text: &'static str) -> Token {
        Token::new(text, GrammaticalRole::Adverbial)
    }

    pub fn preposition(text: &'static str) -> Token {
        Token::new(text, GrammaticalRole::Preposition)
    }

    pub fn conjunction(text: &'static str) -> Token {
        Token::new(text, GrammaticalRole::Conjunction)
    }

    pub fn marker(text: &'static str) -> Token {
        Token::new(text, GrammaticalRole::ClauseMarker)
    }

    pub fn comma() -> Token {
        Token::new(",", GrammaticalRole::Punctuation)
    }

    /// Picks a noun from the given categories, with fallback.
    pub fn noun(
        ctx: &mut CompositionContext,
        categories: &[SemanticCategory],
        role: GrammaticalRole,
    ) -> Token {
        ctx.semantics
            .pick(
                categories,
                PartOfSpeech::Noun,
                ctx.settings.vocabulary_complexity,
                ctx.settings.literary_complexity,
                ctx.settings.randomness,
                ctx.rng,
            )
            .map(|entry| Token::emphasized(entry.word, role))
            .unwrap_or_else(|| Token::emphasized(fallback_word(ctx, FALLBACK_NOUNS), role))
    }

    /// Picks an adjective from the given categories, with fallback.
    /// Returns `None` when the adjective slot is skipped this time.
    pub fn adjective(
        ctx: &mut CompositionContext,
        categories: &[SemanticCategory],
        probability: f32,
    ) -> Option<Token> {
        if !ctx.rng.chance(probability) {
            return None;
        }
        Some(
            ctx.semantics
                .pick(
                    categories,
                    PartOfSpeech::Adjective,
                    ctx.settings.vocabulary_complexity,
                    ctx.settings.literary_complexity,
                    ctx.settings.randomness,
                    ctx.rng,
                )
                .map(|entry| Token::emphasized(entry.word, GrammaticalRole::Modifier))
                .unwrap_or_else(|| {
                    Token::emphasized(
                        fallback_word(ctx, FALLBACK_ADJECTIVES),
                        GrammaticalRole::Modifier,
                    )
                }),
        )
    }

    /// A full noun phrase: `[article] [adjective] noun`, all with roles.
    pub fn noun_phrase(
        ctx: &mut CompositionContext,
        article: ArticleKind,
        role: GrammaticalRole,
        adjective_categories: &[SemanticCategory],
        noun_categories: &[SemanticCategory],
        adjective_probability: f32,
    ) -> Vec<Token> {
        let mut tokens = Vec::with_capacity(3);

        let noun = Self::noun(ctx, noun_categories, role);
        let article_word = match article {
            ArticleKind::Indefinite => indefinite_article(&noun.text),
            ArticleKind::Definite => "the",
        };
        tokens.push(Token::new(article_word, GrammaticalRole::Determiner));

        if let Some(adjective) = Self::adjective(ctx, adjective_categories, adjective_probability) {
            tokens.push(adjective);
        }
        tokens.push(noun);
        tokens
    }

    /// `my [adjective] noun` — possessive noun phrase.
    pub fn my_noun_phrase(
        ctx: &mut CompositionContext,
        role: GrammaticalRole,
        adjective_categories: &[SemanticCategory],
        noun_categories: &[SemanticCategory],
        adjective_probability: f32,
    ) -> Vec<Token> {
        let mut tokens = vec![Self::my()];
        if let Some(adjective) = Self::adjective(ctx, adjective_categories, adjective_probability) {
            tokens.push(adjective);
        }
        tokens.push(Self::noun(ctx, noun_categories, role));
        tokens
    }

    /// `of [adjective] noun` — a genitive tail for a preceding noun.
    pub fn of_phrase(
        ctx: &mut CompositionContext,
        noun_categories: &[SemanticCategory],
    ) -> Vec<Token> {
        let mut tokens = vec![Self::preposition("of")];
        if let Some(adjective) = Self::adjective(
            ctx,
            &[
                SemanticCategory::Fate,
                SemanticCategory::Gothic,
                SemanticCategory::Cosmic,
            ],
            0.35,
        ) {
            tokens.push(adjective);
        }
        tokens.push(Self::noun(ctx, noun_categories, GrammaticalRole::Object));
        tokens
    }

    /// An adverb drawn from the fixed adverb bank, weighted by the
    /// current intensity profile: despair chooses quiet, helpless
    /// adverbs; defiance chooses stubborn ones; fatalism chooses
    /// inevitable ones.
    pub fn intensity_adverb(ctx: &mut CompositionContext) -> Token {
        let bank: Vec<(&str, f32)> = vec![
            ("inevitably", ctx.level(FateDimension::Fatalism)),
            ("irrevocably", ctx.level(FateDimension::Fatalism) * 0.8),
            ("remorselessly", ctx.level(FateDimension::Fatalism) * 0.6),
            ("steadily", ctx.level(FateDimension::Determinism)),
            ("stubbornly", ctx.level(FateDimension::Defiance)),
            ("defiantly", ctx.level(FateDimension::Defiance) * 0.8),
            ("restlessly", ctx.level(FateDimension::Defiance) * 0.5),
            ("quietly", ctx.level(FateDimension::Despair)),
            ("helplessly", ctx.level(FateDimension::Despair) * 0.9),
            ("sorrowfully", ctx.level(FateDimension::Despair) * 0.6),
        ];
        let word = ctx
            .rng
            .weighted(&bank)
            .map_or("inevitably", |choice| *choice);
        Token::new(word, GrammaticalRole::Adverbial)
    }

    /// Contextual synonym replacement on a finished sentence's tokens:
    /// replaces one emphasized word with a graph synonym when possible.
    /// Used by the semantic-variations feature.
    pub fn substitute_synonym(
        tokens: &mut [Token],
        semantics: &Semantics,
        rng: &mut FateRng,
    ) -> bool {
        let candidates: Vec<usize> = tokens
            .iter()
            .enumerate()
            .filter(|(_, token)| token.emphasized)
            .map(|(index, _)| index)
            .collect();
        let Some(index) = rng.choose(&candidates).copied() else {
            return false;
        };
        let Some(synonym) = semantics.synonym_of(&tokens[index].text, rng) else {
            return false;
        };
        tokens[index].text = synonym;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::engine::GenerationSettings;
    use std::sync::OnceLock;

    static SEMANTICS: OnceLock<Semantics> = OnceLock::new();
    static INTENSITY: OnceLock<FateIntensity> = OnceLock::new();
    static SETTINGS: OnceLock<GenerationSettings> = OnceLock::new();

    fn context(rng: &mut FateRng) -> CompositionContext<'_> {
        CompositionContext {
            semantics: SEMANTICS.get_or_init(Semantics::curated),
            intensity: INTENSITY.get_or_init(FateIntensity::submission),
            settings: SETTINGS.get_or_init(GenerationSettings::default),
            rng,
        }
    }

    #[test]
    fn normalize_removes_space_before_punctuation() {
        assert_eq!(
            normalize("decree , and fate ; the end .".into()),
            "decree, and fate; the end."
        );
        assert_eq!(normalize("a  doubled   space".into()), "a doubled space");
    }

    #[test]
    fn noun_phrase_produces_determiner_modifier_object() {
        let mut rng = FateRng::with_seed(3);
        let mut ctx = context(&mut rng);
        for _ in 0..25 {
            let tokens = Phrase::noun_phrase(
                &mut ctx,
                ArticleKind::Indefinite,
                GrammaticalRole::Object,
                &[SemanticCategory::Gothic],
                &[SemanticCategory::Fate],
                0.8,
            );
            assert!(tokens.len() >= 2);
            assert_eq!(tokens[0].role, GrammaticalRole::Determiner);
            let article = tokens[0].text.as_str();
            assert!(article == "a" || article == "an" || article == "the");
            let head = tokens.last().unwrap();
            assert_eq!(head.role, GrammaticalRole::Object);
            assert!(head.emphasized);
        }
    }

    #[test]
    fn intensity_adverb_always_returns_a_known_word() {
        let mut rng = FateRng::with_seed(6);
        let mut ctx = context(&mut rng);
        let known = [
            "inevitably",
            "irrevocably",
            "remorselessly",
            "steadily",
            "stubbornly",
            "defiantly",
            "restlessly",
            "quietly",
            "helplessly",
            "sorrowfully",
        ];
        for _ in 0..100 {
            let token = Phrase::intensity_adverb(&mut ctx);
            assert!(known.contains(&token.text.as_str()), "{}", token.text);
        }
    }
}
