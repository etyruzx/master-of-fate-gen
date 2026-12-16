//! Master of Fate — website edition.
//!
//! A thin wasm-bound facade over the shared core engine, exposing every
//! surface the desktop interface drives: generation with token analysis,
//! the fate-intensity profile and its presets, the generation dials, the
//! lexicon with its filters, and the deterministic atmosphere.

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

use master_of_fate_core::fate::{FateDimension, FateIntensity};
use master_of_fate_core::generator::{
    FateRng, GenerationEngine, GenerationStyle, GrammaticalRole, SentenceLength,
};
use master_of_fate_core::vocabulary::{PartOfSpeech, SemanticCategory, VocabularyEntry};

/// The six fate dimensions, as the website names them.
const DIMENSIONS: [(FateDimension, &str); 6] = [
    (FateDimension::Fatalism, "fatalism"),
    (FateDimension::Defiance, "defiance"),
    (FateDimension::Nihilism, "nihilism"),
    (FateDimension::Despair, "despair"),
    (FateDimension::Existentialism, "existentialism"),
    (FateDimension::Determinism, "determinism"),
];

/// How many embers drift through the hall at once. Must match the
/// desktop edition's atmosphere.
const EMBER_COUNT: usize = 22;

/// The seed of the deterministic ember cast — the same seed, the same
/// embers, in both editions: the room remembers its dead.
const EMBER_SEED: u64 = 0x5EED_FA7E;

fn parse_style(name: &str) -> Option<GenerationStyle> {
    GenerationStyle::ALL
        .into_iter()
        .find(|s| s.name().eq_ignore_ascii_case(name))
}

fn parse_length(name: &str) -> Option<SentenceLength> {
    match name.to_ascii_lowercase().as_str() {
        "short" => Some(SentenceLength::Short),
        "long" => Some(SentenceLength::Long),
        _ => Some(SentenceLength::Medium),
    }
}

fn parse_complexity(name: &str) -> Option<master_of_fate_core::vocabulary::ComplexityLevel> {
    use master_of_fate_core::vocabulary::ComplexityLevel;
    match name.to_ascii_lowercase().as_str() {
        "simple" => Some(ComplexityLevel::Simple),
        "moderate" => Some(ComplexityLevel::Moderate),
        "sophisticated" => Some(ComplexityLevel::Sophisticated),
        "arcane" => Some(ComplexityLevel::Arcane),
        _ => None,
    }
}

fn parse_category(name: &str) -> Option<SemanticCategory> {
    SemanticCategory::all()
        .iter()
        .copied()
        .find(|c| c.to_string().eq_ignore_ascii_case(name))
}

fn parse_pos(name: &str) -> PartOfSpeech {
    match name.to_ascii_lowercase().as_str() {
        "verb" => PartOfSpeech::Verb,
        "adjective" => PartOfSpeech::Adjective,
        "adverb" => PartOfSpeech::Adverb,
        "pronoun" => PartOfSpeech::Pronoun,
        "preposition" => PartOfSpeech::Preposition,
        "conjunction" => PartOfSpeech::Conjunction,
        "interjection" => PartOfSpeech::Interjection,
        "article" => PartOfSpeech::Article,
        "determiner" => PartOfSpeech::Determiner,
        "propernoun" => PartOfSpeech::ProperNoun,
        _ => PartOfSpeech::Noun,
    }
}

/// One request to the oracle. Every field is optional; anything omitted
/// keeps its previous value, so the page only sends what changed.
#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct Request {
    style: Option<String>,
    sentence_length: Option<String>,
    vocabulary_complexity: Option<String>,
    literary_complexity: Option<f32>,
    randomness: Option<f32>,
    metaphorical_intensity: Option<f32>,
    intensity: Option<IntensityOverride>,
    seed: Option<u64>,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct IntensityOverride {
    fatalism: Option<f32>,
    defiance: Option<f32>,
    nihilism: Option<f32>,
    despair: Option<f32>,
    existentialism: Option<f32>,
    determinism: Option<f32>,
}

impl IntensityOverride {
    fn apply(&self, intensity: &mut FateIntensity) {
        for (dimension, name) in DIMENSIONS {
            if let Some(level) = self.level(name) {
                intensity.set_level(dimension, level);
            }
        }
    }

    fn level(&self, name: &str) -> Option<f32> {
        match name {
            "fatalism" => self.fatalism,
            "defiance" => self.defiance,
            "nihilism" => self.nihilism,
            "despair" => self.despair,
            "existentialism" => self.existentialism,
            "determinism" => self.determinism,
            _ => None,
        }
    }
}

/// One composed token, with its emphasis, for the inscription renderer.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct TokenOut {
    text: String,
    emphasized: bool,
    punctuation: bool,
}

/// The response: the utterance, its tokens, and everything worth showing.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Response {
    text: String,
    tokens: Vec<TokenOut>,
    style: String,
    template_name: String,
    characterization: String,
    intensity: IntensityProfile,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct IntensityProfile {
    fatalism: f32,
    defiance: f32,
    nihilism: f32,
    despair: f32,
    existentialism: f32,
    determinism: f32,
}

impl IntensityProfile {
    fn of(intensity: &FateIntensity) -> Self {
        let level = |d| intensity.level(d);
        Self {
            fatalism: level(FateDimension::Fatalism),
            defiance: level(FateDimension::Defiance),
            nihilism: level(FateDimension::Nihilism),
            despair: level(FateDimension::Despair),
            existentialism: level(FateDimension::Existentialism),
            determinism: level(FateDimension::Determinism),
        }
    }
}

/// A vocabulary entry as the lexicon panel renders it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EntryOut {
    word: String,
    part_of_speech: String,
    complexity: String,
    connotation: String,
    definition: String,
    synonyms: Vec<String>,
    example_usage: Option<String>,
    excluded: bool,
}

impl EntryOut {
    fn of(entry: &VocabularyEntry, excluded: bool) -> Self {
        Self {
            word: entry.word.clone(),
            part_of_speech: entry.part_of_speech.to_string(),
            complexity: format!("{:?}", entry.complexity),
            connotation: format!("{:?}", entry.connotation),
            definition: entry.definition.clone(),
            synonyms: entry.synonyms.clone(),
            example_usage: entry.example_usage.clone(),
            excluded,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct LexiconOut {
    entries: Vec<EntryOut>,
    word_count: usize,
    banished: usize,
}

/// One intensity preset, as the dials offer it.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PresetOut {
    name: &'static str,
    intensity: IntensityProfile,
}

/// The choreography of one ember, generated in Rust with the same seed
/// as the desktop edition so both halls burn identically.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct EmberOut {
    x_base: f32,
    sway: f32,
    size: f32,
    duration_secs: f32,
    phase: f32,
    gold: bool,
}

/// The stateful oracle: one engine, re-tuned by every request.
#[wasm_bindgen]
pub struct Oracle {
    engine: GenerationEngine,
    /// A style pinned by the latest request's `style` field; `None` means
    /// "let the intensity profile choose". Persists between calls so the
    /// page can send only what changed.
    pending_style: Option<GenerationStyle>,
}

#[wasm_bindgen]
impl Oracle {
    /// Creates an oracle over the curated offline lexicon.
    #[wasm_bindgen(constructor)]
    pub fn new() -> Oracle {
        Oracle {
            engine: GenerationEngine::curated(),
            pending_style: None,
        }
    }

    /// Generates one utterance from a request object (see [`Request`]).
    pub fn generate(&mut self, request: JsValue) -> Result<JsValue, JsValue> {
        let request: Request = serde_wasm_bindgen::from_value(request)
            .map_err(|e| JsValue::from_str(&format!("bad request: {e}")))?;

        self.pending_style = match request.style.as_deref() {
            Some(name) => Some(parse_style(name)
                .ok_or_else(|| JsValue::from_str(&format!("unknown style: {name}")))?),
            None => None,
        };

        let mut settings = self.engine.settings().clone();
        if let Some(name) = request.sentence_length.as_deref() {
            settings.sentence_length = parse_length(name)
                .ok_or_else(|| JsValue::from_str(&format!("unknown length: {name}")))?;
        }
        if let Some(name) = request.vocabulary_complexity.as_deref() {
            settings.vocabulary_complexity = parse_complexity(name)
                .ok_or_else(|| JsValue::from_str(&format!("unknown complexity: {name}")))?;
        }
        if let Some(v) = request.literary_complexity {
            settings.literary_complexity = v;
        }
        if let Some(v) = request.randomness {
            settings.randomness = v;
        }
        if let Some(v) = request.metaphorical_intensity {
            settings.metaphorical_intensity = v;
        }
        self.engine.set_settings(settings);

        if let Some(over) = &request.intensity {
            let mut intensity = self.engine.intensity().clone();
            over.apply(&mut intensity);
            self.engine.set_intensity(intensity);
        }

        let generated = match (self.pending_style, request.seed) {
            (Some(style), Some(seed)) => self.engine.generate_seeded(Some(style), seed),
            (Some(style), None) => self.engine.generate(Some(style)),
            (None, Some(seed)) => self.engine.generate_seeded(None, seed),
            (None, None) => self.engine.generate(None),
        };

        let response = Response {
            text: generated.text().to_string(),
            tokens: generated
                .tokens()
                .iter()
                .map(|token| TokenOut {
                    text: token.text.clone(),
                    emphasized: token.emphasized,
                    punctuation: matches!(token.role, GrammaticalRole::Punctuation),
                })
                .collect(),
            style: generated.style().name().to_string(),
            template_name: generated.template_name().to_string(),
            characterization: generated.intensity().characterization().to_string(),
            intensity: IntensityProfile::of(generated.intensity()),
        };
        serde_wasm_bindgen::to_value(&response)
            .map_err(|e| JsValue::from_str(&format!("encode failed: {e}")))
    }

    /// The current fate-intensity profile.
    pub fn intensity(&self) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(&IntensityProfile::of(self.engine.intensity()))
            .map_err(|e| JsValue::from_str(&format!("encode failed: {e}")))
    }

    /// The five named intensity presets, in the dials' order.
    pub fn presets(&self) -> Result<JsValue, JsValue> {
        let presets = [
            ("Resolute Submission", FateIntensity::submission()),
            ("Futile Defiance", FateIntensity::futile_defiance()),
            ("Desolation", FateIntensity::desolation()),
            ("The Struggle", FateIntensity::struggle()),
            ("Clockwork", FateIntensity::clockwork()),
        ]
        .into_iter()
        .map(|(name, intensity)| PresetOut {
            name,
            intensity: IntensityProfile::of(&intensity),
        })
        .collect::<Vec<_>>();
        serde_wasm_bindgen::to_value(&presets).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// The current generation dials, as the settings panel shows them.
    pub fn settings(&self) -> Result<JsValue, JsValue> {
        #[derive(Serialize)]
        #[serde(rename_all = "camelCase")]
        struct SettingsOut {
            vocabulary_complexity: String,
            sentence_length: String,
            literary_complexity: f32,
            randomness: f32,
            metaphorical_intensity: f32,
        }
        let s = self.engine.settings();
        let out = SettingsOut {
            vocabulary_complexity: format!("{:?}", s.vocabulary_complexity),
            sentence_length: format!("{:?}", s.sentence_length),
            literary_complexity: s.literary_complexity,
            randomness: s.randomness,
            metaphorical_intensity: s.metaphorical_intensity,
        };
        serde_wasm_bindgen::to_value(&out).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// The seven style names, in canonical order.
    pub fn styles(&self) -> Vec<JsValue> {
        GenerationStyle::ALL
            .iter()
            .map(|s| JsValue::from_str(s.name()))
            .collect()
    }

    /// The six fate-dimension names, in canonical order.
    pub fn dimensions(&self) -> Vec<JsValue> {
        DIMENSIONS
            .iter()
            .map(|(_, name)| JsValue::from_str(name))
            .collect()
    }

    /// The ten thematic lexicon categories, in canonical order.
    pub fn categories(&self) -> Vec<JsValue> {
        SemanticCategory::all()
            .iter()
            .map(|c| JsValue::from_str(&c.to_string()))
            .collect()
    }

    /// The lexicon under a category filter (`None` for every word).
    pub fn lexicon(&self, category: Option<String>) -> Result<JsValue, JsValue> {
        let database = self.engine.semantics().database();
        let entries: Vec<EntryOut> = match category.as_deref().and_then(parse_category) {
            Some(category) => database
                .matching(master_of_fate_core::vocabulary::database::SelectionFilter::new()
                    .in_category(category))
                .into_iter()
                .map(|entry| EntryOut::of(entry, self.engine.is_excluded(&entry.word)))
                .collect(),
            None => database
                .all_words()
                .into_iter()
                .map(|entry| EntryOut::of(entry, self.engine.is_excluded(&entry.word)))
                .collect(),
        };
        let out = LexiconOut {
            word_count: database.count(),
            banished: self.engine.excluded_words().len(),
            entries,
        };
        serde_wasm_bindgen::to_value(&out).map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// The word of the day: one unusual word, chosen deterministically by
    /// the calendar, that the database vouches for.
    pub fn word_of_the_day(&self, ordinal: u32) -> Result<JsValue, JsValue> {
        let words = self.engine.semantics().database().all_words();
        let entry = words
            .get(ordinal as usize % words.len().max(1))
            .ok_or_else(|| JsValue::from_str("the lexicon is empty"))?;
        serde_wasm_bindgen::to_value(&EntryOut::of(
            entry,
            self.engine.is_excluded(&entry.word),
        ))
        .map_err(|e| JsValue::from_str(&e.to_string()))
    }

    /// Banishes a word from generation — or calls it back.
    pub fn toggle_excluded(&mut self, word: &str) {
        let word = word.trim().to_lowercase();
        if word.is_empty() {
            return;
        }
        if self.engine.is_excluded(&word) {
            self.engine.include_word(&word);
        } else {
            self.engine.exclude_word(&word);
        }
    }

    /// Admits a word the oracle brought back into the living lexicon,
    /// replacing any earlier entry for the same lemma.
    pub fn admit_word(
        &mut self,
        word: &str,
        part_of_speech: Option<String>,
        definition: String,
        example: Option<String>,
    ) {
        let entry = VocabularyEntry {
            word: word.trim().to_lowercase(),
            part_of_speech: part_of_speech
                .as_deref()
                .map(parse_pos)
                .unwrap_or(PartOfSpeech::Noun),
            definition,
            semantic_category: SemanticCategory::Philosophy,
            synonyms: Vec::new(),
            antonyms: Vec::new(),
            connotation: master_of_fate_core::vocabulary::Connotation::Neutral,
            complexity: master_of_fate_core::vocabulary::ComplexityLevel::Moderate,
            example_usage: example,
            grammatical_metadata: Default::default(),
            source: master_of_fate_core::vocabulary::VocabularySource::DictionaryApi,
        };
        self.engine.enrich(entry);
    }

    /// The deterministic ember cast — identical to the desktop hall's.
    pub fn ember_cast(&self) -> Result<JsValue, JsValue> {
        serde_wasm_bindgen::to_value(&ember_cast_specs())
            .map_err(|e| JsValue::from_str(&e.to_string()))
    }
}

/// The deterministic ember cast, generated in Rust with the same seed as
/// the desktop edition: the same seed, the same embers, the same hall.
fn ember_cast_specs() -> Vec<EmberOut> {
    let mut rng = FateRng::with_seed(EMBER_SEED);
    (0..EMBER_COUNT)
        .map(|_| EmberOut {
            x_base: rng.next_f32(),
            sway: 0.02 + rng.next_f32() * 0.06,
            size: 2.0 + rng.next_f32() * 3.5,
            duration_secs: 14.0 + rng.next_f32() * 18.0,
            phase: rng.next_f32(),
            gold: rng.next_f32() < 0.4,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_names_round_trip() {
        for style in GenerationStyle::ALL {
            assert_eq!(parse_style(style.name()), Some(style));
        }
    }

    #[test]
    fn length_names_round_trip() {
        assert_eq!(parse_length("short"), Some(SentenceLength::Short));
        assert_eq!(parse_length("medium"), Some(SentenceLength::Medium));
        assert_eq!(parse_length("long"), Some(SentenceLength::Long));
        assert_eq!(parse_length("nonsense"), Some(SentenceLength::Medium));
    }

    #[test]
    fn complexity_names_round_trip() {
        use master_of_fate_core::vocabulary::ComplexityLevel;
        for level in [
            ComplexityLevel::Simple,
            ComplexityLevel::Moderate,
            ComplexityLevel::Sophisticated,
            ComplexityLevel::Arcane,
        ] {
            assert_eq!(parse_complexity(&format!("{level:?}")), Some(level));
        }
    }

    #[test]
    fn ember_cast_matches_desktop_ranges() {
        let cast = ember_cast_specs();
        assert_eq!(cast.len(), EMBER_COUNT);
        let gold = cast.iter().filter(|e| e.gold).count();
        assert!(gold > 0 && gold < EMBER_COUNT);
        for ember in &cast {
            assert!((0.0..1.0).contains(&ember.x_base));
            assert!((0.0..0.1).contains(&ember.sway));
            assert!((2.0..6.0).contains(&ember.size));
            assert!((14.0..32.0).contains(&ember.duration_secs));
            assert!((0.0..1.0).contains(&ember.phase));
        }
    }
}
