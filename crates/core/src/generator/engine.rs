//! The generation engine: the public face of sentence composition.
//!
//! The engine owns the semantics layer, the intensity profile, and the
//! generation settings; it selects a style and a template, steers them
//! with the fate-intensity weights, and returns a fully analyzed
//! [`GeneratedSentence`]. It knows nothing about GPUI.

use serde::{Deserialize, Serialize};
use std::collections::VecDeque;

use crate::fate::{FateDimension, FateIntensity};
use crate::vocabulary::VocabularyEntry;

use super::composition::{ComposedSentence, CompositionContext};
use super::randomizer::FateRng;
use super::semantics::Semantics;
use super::templates::{self, TemplateDef};

/// The seven generation styles.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum GenerationStyle {
    Philosophical,
    Poetic,
    Existential,
    Gothic,
    Cosmic,
    Fatalistic,
    Literary,
}

impl GenerationStyle {
    pub const ALL: [GenerationStyle; 7] = [
        GenerationStyle::Philosophical,
        GenerationStyle::Poetic,
        GenerationStyle::Existential,
        GenerationStyle::Gothic,
        GenerationStyle::Cosmic,
        GenerationStyle::Fatalistic,
        GenerationStyle::Literary,
    ];

    pub fn name(self) -> &'static str {
        match self {
            GenerationStyle::Philosophical => "Philosophical",
            GenerationStyle::Poetic => "Poetic",
            GenerationStyle::Existential => "Existential",
            GenerationStyle::Gothic => "Gothic",
            GenerationStyle::Cosmic => "Cosmic",
            GenerationStyle::Fatalistic => "Fatalistic",
            GenerationStyle::Literary => "Literary",
        }
    }
}

/// Preferred structural length of a generated sentence.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SentenceLength {
    Short,
    Medium,
    Long,
}

/// Tunable generation settings (the "Generation Settings" panel).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GenerationSettings {
    /// Caps the complexity of words drawn from the vocabulary.
    pub vocabulary_complexity: crate::vocabulary::ComplexityLevel,
    /// Preferred structural length of sentences.
    pub sentence_length: SentenceLength,
    /// `0.0..=1.0` — bias toward rarer, more elaborate vocabulary.
    pub literary_complexity: f32,
    /// `0.0..=1.0` — how freely the generator may deviate from bias.
    pub randomness: f32,
    /// `0.0..=1.0` — appetite for metaphorical construction.
    pub metaphorical_intensity: f32,
}

impl Default for GenerationSettings {
    fn default() -> Self {
        Self {
            vocabulary_complexity: crate::vocabulary::ComplexityLevel::Arcane,
            sentence_length: SentenceLength::Medium,
            literary_complexity: 0.5,
            randomness: 0.35,
            metaphorical_intensity: 0.5,
        }
    }
}

impl GenerationSettings {
    fn clamp(&mut self) {
        self.literary_complexity = self.literary_complexity.clamp(0.0, 1.0);
        self.randomness = self.randomness.clamp(0.0, 1.0);
        self.metaphorical_intensity = self.metaphorical_intensity.clamp(0.0, 1.0);
    }
}

/// A generated sentence with its full compositional analysis.
#[derive(Debug, Clone)]
pub struct GeneratedSentence {
    composed: ComposedSentence,
}

impl GeneratedSentence {
    pub fn text(&self) -> &str {
        self.composed.text()
    }

    pub fn style(&self) -> GenerationStyle {
        self.composed.style
    }

    pub fn template_name(&self) -> &'static str {
        self.composed.template_name
    }

    pub fn tokens(&self) -> &[super::composition::Token] {
        self.composed.tokens()
    }

    pub fn emphasized_words(&self) -> Vec<&str> {
        self.composed.emphasized_words()
    }

    pub fn intensity(&self) -> &FateIntensity {
        &self.composed.intensity
    }
}

/// Owns generation state and produces analyzed sentences.
pub struct GenerationEngine {
    semantics: Semantics,
    intensity: FateIntensity,
    settings: GenerationSettings,
    rng: FateRng,
    /// Recently used templates, so consecutive sentences vary structurally.
    recent_templates: VecDeque<&'static str>,
    /// Words spoken in recent decrees, so consecutive sentences vary
    /// in vocabulary as well as in structure.
    recent_words: VecDeque<String>,
}

/// How many recent template names are remembered to avoid repetition.
const RECENT_MEMORY: usize = 4;
/// How many recently spoken words are demoted during selection.
const RECENT_WORD_MEMORY: usize = 12;

impl GenerationEngine {
    /// Builds an engine from explicit parts.
    pub fn new(
        semantics: Semantics,
        intensity: FateIntensity,
        settings: GenerationSettings,
        rng: FateRng,
    ) -> Self {
        let mut engine = Self {
            semantics,
            intensity,
            settings,
            rng,
            recent_templates: VecDeque::new(),
            recent_words: VecDeque::new(),
        };
        engine.settings.clamp();
        engine.semantics.refresh_weights(&engine.intensity);
        engine
    }

    /// An engine over the curated offline lexicon with default settings.
    pub fn curated() -> Self {
        Self::new(
            Semantics::curated(),
            FateIntensity::default(),
            GenerationSettings::default(),
            FateRng::new(),
        )
    }

    pub fn intensity(&self) -> &FateIntensity {
        &self.intensity
    }

    /// Replaces the intensity profile; selection weights are re-derived.
    pub fn set_intensity(&mut self, intensity: FateIntensity) {
        self.intensity = intensity;
        self.semantics.refresh_weights(&self.intensity);
    }

    pub fn settings(&self) -> &GenerationSettings {
        &self.settings
    }

    pub fn set_settings(&mut self, settings: GenerationSettings) {
        let mut settings = settings;
        settings.clamp();
        self.settings = settings;
    }

    pub fn semantics(&self) -> &Semantics {
        &self.semantics
    }

    /// Banishes a word from generation. It stays in the lexicon, dimmed,
    /// until it is restored.
    pub fn exclude_word(&mut self, word: &str) {
        self.semantics.database_mut().exclude_word(word);
    }

    /// Returns a banished word to the forge.
    pub fn include_word(&mut self, word: &str) {
        self.semantics.database_mut().include_word(word);
    }

    /// Whether the word is currently banished from generation.
    pub fn is_excluded(&self, word: &str) -> bool {
        self.semantics.database().is_excluded(word)
    }

    /// Every word currently banished from generation.
    pub fn excluded_words(&self) -> Vec<String> {
        self.semantics
            .database()
            .excluded_words()
            .map(str::to_string)
            .collect()
    }

    /// Admits a word the oracle brought back into the engine's living
    /// lexicon, replacing any earlier entry for the same lemma.
    pub fn enrich(&mut self, entry: VocabularyEntry) {
        self.semantics.database_mut().add_entry(entry);
    }

    /// Generates one sentence. When `style` is `None`, the style is
    /// chosen by weighting every template's structural affinity with the
    /// current intensity profile.
    pub fn generate(&mut self, style: Option<GenerationStyle>) -> GeneratedSentence {
        let mut rng = self.rng.clone();
        let generated = self.generate_with_rng(style, &mut rng);
        self.rng = rng;
        generated
    }

    /// Generates with a fixed seed: identical seeds and state produce
    /// identical sentences. Used by tests and semantic variations.
    pub fn generate_seeded(
        &mut self,
        style: Option<GenerationStyle>,
        seed: u64,
    ) -> GeneratedSentence {
        let mut rng = FateRng::with_seed(seed);
        self.generate_with_rng(style, &mut rng)
    }

    fn generate_with_rng(
        &mut self,
        style: Option<GenerationStyle>,
        rng: &mut FateRng,
    ) -> GeneratedSentence {
        let chosen_style =
            style.unwrap_or_else(|| Self::choose_style(rng, &self.intensity, &self.settings));
        let template = self.choose_template(chosen_style, rng);

        let composed = {
            let mut context = CompositionContext {
                semantics: &self.semantics,
                intensity: &self.intensity,
                settings: &self.settings,
                rng,
                used_words: Vec::new(),
                recent_words: self.recent_words.iter().cloned().collect(),
            };
            let tokens = (template.build)(&mut context);
            let composed =
                ComposedSentence::new(tokens, chosen_style, template.name, self.intensity.clone());
            // Whatever this sentence said, the next few decrees would
            // rather say something else.
            for word in context.used_words {
                self.recent_words.push_back(word);
            }
            while self.recent_words.len() > RECENT_WORD_MEMORY {
                self.recent_words.pop_front();
            }
            composed
        };

        self.remember_template(template.name);
        GeneratedSentence { composed }
    }

    /// Chooses a style by total template affinity with the profile,
    /// with metaphorical appetite boosting the poetic register.
    fn choose_style(
        rng: &mut FateRng,
        intensity: &FateIntensity,
        settings: &GenerationSettings,
    ) -> GenerationStyle {
        let weighted: Vec<(GenerationStyle, f32)> = GenerationStyle::ALL
            .iter()
            .map(|style| {
                let affinity: f32 = templates::for_style(*style)
                    .iter()
                    .map(|template| Self::template_affinity(template, intensity))
                    .sum();
                let poetic_boost = if *style == GenerationStyle::Poetic {
                    settings.metaphorical_intensity * 1.5
                } else {
                    0.0
                };
                (*style, affinity + poetic_boost)
            })
            .collect();
        *rng.weighted(&weighted)
            .unwrap_or(&GenerationStyle::Fatalistic)
    }

    /// Chooses a template within a style, honoring length preference,
    /// intensity affinity, randomness, and recent-template memory.
    fn choose_template(&self, style: GenerationStyle, rng: &mut FateRng) -> &'static TemplateDef {
        let candidates = templates::for_style(style);
        let first: &'static TemplateDef = candidates[0];
        let weighted: Vec<(&'static TemplateDef, f32)> = candidates
            .into_iter()
            .map(|template| {
                let mut weight = Self::template_affinity(template, &self.intensity);

                // Structural length preference.
                if template.length == self.settings.sentence_length {
                    weight *= 2.0;
                } else {
                    weight *= 0.4;
                }

                // Freshness: recently used templates are demoted, not
                // forbidden, so a sparse style can still repeat.
                if self.recent_templates.contains(&template.name) {
                    weight *= 0.15;
                }

                // Randomness flattens the weighting for variety.
                weight *= 1.0 + rng.next_f32() * self.settings.randomness;
                (template, weight)
            })
            .collect();

        rng.weighted(&weighted).copied().unwrap_or(first)
    }

    /// Structural affinity of a template with the current profile: each
    /// listed dimension contributes its intensity level.
    fn template_affinity(template: &TemplateDef, intensity: &FateIntensity) -> f32 {
        1.0 + template
            .dimensions
            .iter()
            .map(|dimension| intensity.level(*dimension))
            .sum::<f32>()
            * 1.5
    }

    fn remember_template(&mut self, name: &'static str) {
        self.recent_templates.push_back(name);
        while self.recent_templates.len() > RECENT_MEMORY {
            self.recent_templates.pop_front();
        }
    }

    /// One semantic variation of a previous generation: same style and
    /// profile, fresh seed, with one vocabulary synonym substituted when
    /// the graph can offer one.
    pub fn variation_of(&mut self, previous: &GeneratedSentence) -> GeneratedSentence {
        let seed = self.rng.next_f32().to_bits() as u64;
        let mut rng = FateRng::with_seed(seed.rotate_left(1));
        let mut generated = self.generate_seeded(Some(previous.style()), seed);

        let mut substituted = generated.composed.tokens().to_vec();
        if super::composition::Phrase::substitute_synonym(
            &mut substituted,
            &self.semantics,
            &mut rng,
        ) {
            generated.composed = ComposedSentence::new(
                substituted,
                previous.style(),
                generated.composed.template_name,
                self.intensity.clone(),
            );
        }
        generated
    }
}

impl GeneratedSentence {
    /// The dominant dimension of the profile this sentence was made under.
    pub fn dominant_dimension(&self) -> FateDimension {
        self.intensity().dominant()[0].0
    }
}

// The variation seed salt was removed; variations are salted by rotating
// the fresh seed instead.

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generator::composition::{FALLBACK_WORDS, GrammaticalRole};
    use crate::vocabulary::ComplexityLevel;

    fn engine_with(seed: u64, intensity: FateIntensity) -> GenerationEngine {
        let mut engine = GenerationEngine::curated();
        engine.set_intensity(intensity);
        engine.rng = FateRng::with_seed(seed);
        engine
    }

    #[test]
    fn exclusion_banishes_and_restores_a_word() {
        let mut engine = engine_with(0x9, FateIntensity::balanced());
        assert!(engine.semantics().database().get("fate").is_some());
        assert!(!engine.is_excluded("fate"));

        engine.exclude_word("Fate");
        assert!(engine.is_excluded("fate"));
        assert!(engine.excluded_words().contains(&"fate".to_string()));

        // A thousand utterances, and the banished word never falls.
        for _ in 0..1_000 {
            let sentence = engine.generate(None);
            let offending = sentence
                .text()
                .split_whitespace()
                .map(|word| word.trim_matches(|c: char| !c.is_alphanumeric()))
                .any(|word| word.eq_ignore_ascii_case("fate"));
            assert!(
                !offending,
                "the banished word was uttered: {}",
                sentence.text()
            );
        }

        engine.include_word("fate");
        assert!(!engine.is_excluded("fate"));
        assert!(engine.excluded_words().is_empty());
    }

    #[test]
    fn enrichment_admits_the_oracles_words() {
        let mut engine = engine_with(0xA, FateIntensity::balanced());
        assert!(engine.semantics().database().get("inevitable").is_none());

        let entry = crate::vocabulary::VocabularyEntry {
            word: "inevitable".to_string(),
            part_of_speech: crate::vocabulary::PartOfSpeech::Adjective,
            definition: "impossible to avoid or prevent".to_string(),
            semantic_category: crate::vocabulary::SemanticCategory::Philosophy,
            synonyms: vec!["unavoidable".to_string()],
            antonyms: Vec::new(),
            connotation: crate::vocabulary::Connotation::Ominous,
            complexity: crate::vocabulary::ComplexityLevel::Sophisticated,
            example_usage: Some("the inevitable end".to_string()),
            grammatical_metadata: Default::default(),
            source: crate::vocabulary::VocabularySource::DictionaryApi,
        };
        engine.enrich(entry);

        let admitted = engine
            .semantics()
            .database()
            .get("inevitable")
            .expect("the oracle's word joined the lexicon");
        assert_eq!(admitted.definition, "impossible to avoid or prevent");
        assert_eq!(
            admitted.source,
            crate::vocabulary::VocabularySource::DictionaryApi
        );

        // What was admitted can be banished like any other word.
        engine.exclude_word("Inevitable");
        assert!(engine.is_excluded("inevitable"));
    }

    #[test]
    fn every_style_generates_well_formed_sentences() {
        let mut engine = engine_with(21, FateIntensity::submission());
        for style in GenerationStyle::ALL {
            let mut saw_a_sentence = false;
            for _ in 0..10 {
                let generated = engine.generate(Some(style));
                let text = generated.text();
                assert!(!text.is_empty());
                assert!(text.ends_with('.'), "no terminal period: {text}");
                assert!(
                    text.chars().next().unwrap().is_uppercase(),
                    "not capitalized: {text}"
                );
                assert!(!text.contains(" ,"), "orphan comma: {text}");
                assert!(!text.contains("  "), "double space: {text}");
                assert!(
                    generated
                        .tokens()
                        .iter()
                        .any(|t| t.role == GrammaticalRole::Subject),
                    "no subject token in: {text}"
                );
                assert!(
                    generated
                        .tokens()
                        .iter()
                        .any(|t| t.role == GrammaticalRole::Verb),
                    "no verb token in: {text}"
                );
                saw_a_sentence = true;
            }
            assert!(saw_a_sentence);
        }
    }

    #[test]
    fn unstyled_generation_covers_many_styles() {
        let mut engine = engine_with(5, FateIntensity::balanced());
        let mut styles_seen = std::collections::HashSet::new();
        for _ in 0..60 {
            styles_seen.insert(engine.generate(None).style());
        }
        assert!(
            styles_seen.len() >= 4,
            "unstyled generation collapsed to {styles_seen:?}"
        );
    }

    #[test]
    fn seeded_generation_is_deterministic() {
        let mut a = engine_with(77, FateIntensity::desolation());
        let mut b = engine_with(77, FateIntensity::desolation());
        for _ in 0..20 {
            assert_eq!(a.generate(None).text(), b.generate(None).text());
        }
        for seed in [1, 2, 3] {
            assert_eq!(
                a.generate_seeded(Some(GenerationStyle::Gothic), seed)
                    .text(),
                b.generate_seeded(Some(GenerationStyle::Gothic), seed)
                    .text()
            );
        }
    }

    #[test]
    fn despairing_profiles_pull_toward_gothic_expression() {
        let mut dark = engine_with(13, FateIntensity::desolation());
        let mut earnest = engine_with(13, FateIntensity::struggle());
        let mut dark_gothic = 0;
        let mut earnest_gothic = 0;
        for _ in 0..400 {
            if dark.generate(None).style() == GenerationStyle::Gothic {
                dark_gothic += 1;
            }
            if earnest.generate(None).style() == GenerationStyle::Gothic {
                earnest_gothic += 1;
            }
        }
        assert!(
            dark_gothic > earnest_gothic,
            "desolation produced {dark_gothic} gothic, struggle {earnest_gothic}"
        );
    }

    #[test]
    fn recent_templates_are_demoted_but_not_forbidden() {
        let mut engine = engine_with(3, FateIntensity::submission());
        let mut names = std::collections::HashSet::new();
        for _ in 0..30 {
            names.insert(
                engine
                    .generate(Some(GenerationStyle::Philosophical))
                    .template_name(),
            );
        }
        // Philosophical has three templates; repetition memory must not
        // collapse generation onto a single one.
        assert!(names.len() >= 2, "collapsed to {names:?}");
    }

    #[test]
    fn settings_are_clamped_and_complexity_respected() {
        let mut engine = engine_with(8, FateIntensity::balanced());
        let mut settings = GenerationSettings {
            vocabulary_complexity: ComplexityLevel::Simple,
            literary_complexity: 9.0,
            randomness: -2.0,
            metaphorical_intensity: 5.0,
            ..GenerationSettings::default()
        };
        settings.sentence_length = SentenceLength::Short;
        engine.set_settings(settings);
        assert_eq!(engine.settings().literary_complexity, 1.0);
        assert_eq!(engine.settings().randomness, 0.0);
        for _ in 0..20 {
            let generated = engine.generate(None);
            for token in generated.tokens() {
                // Database-picked words respect the complexity cap; the
                // fixed fallback bank bypasses it by design, so fallback
                // words are the only permitted exceptions.
                if let Some(entry) = engine.semantics().database().get(&token.text) {
                    assert!(
                        entry.complexity <= ComplexityLevel::Simple
                            || FALLBACK_WORDS.contains(&token.text.as_str()),
                        "token {} has complexity {:?} beyond the cap",
                        token.text,
                        entry.complexity
                    );
                }
            }
        }
    }

    #[test]
    fn variation_preserves_style_and_changes_sometimes() {
        let mut engine = engine_with(31, FateIntensity::submission());
        let first = engine.generate(Some(GenerationStyle::Gothic));
        let mut changed = 0;
        for _ in 0..10 {
            let variation = engine.variation_of(&first);
            assert_eq!(variation.style(), GenerationStyle::Gothic);
            if variation.text() != first.text() {
                changed += 1;
            }
        }
        assert!(changed > 0, "variations never diverged from the original");
    }
}
