//! The semantics layer: weighted, grammar-constrained word selection.
//!
//! [`Semantics`] fuses the vocabulary database, the semantic graph, and
//! the weights derived from the fate-intensity profile into one service
//! the composer can consult while filling template slots.

use crate::fate::{FateIntensity, SemanticWeights};
use crate::vocabulary::semantic_graph::SemanticGraph;
use crate::vocabulary::{
    ComplexityLevel, PartOfSpeech, SemanticCategory, VocabularyDatabase, VocabularyEntry,
};

use super::randomizer::FateRng;

/// Words the composer would rather not repeat. Repetition inside the
/// current sentence is all but forbidden; a word used in a recent
/// sentence is merely demoted, so a small lexicon never collapses onto
/// a single word.
#[derive(Debug, Default, Clone)]
pub struct Avoid {
    /// Words already chosen for the sentence being composed.
    pub this_sentence: Vec<String>,
    /// Words used in the last few sentences.
    pub across_sentences: Vec<String>,
}

impl Avoid {
    fn contains(&self, word: &str) -> Option<bool> {
        if self
            .this_sentence
            .iter()
            .any(|w| w.eq_ignore_ascii_case(word))
        {
            return Some(true);
        }
        Some(
            self.across_sentences
                .iter()
                .any(|w| w.eq_ignore_ascii_case(word)),
        )
    }
}

/// Weighted, category- and connotation-aware word selection over a
/// vocabulary database and its semantic graph.
#[derive(Debug, Clone)]
pub struct Semantics {
    database: VocabularyDatabase,
    graph: SemanticGraph,
    weights: SemanticWeights,
}

impl Semantics {
    /// Builds a semantics layer from explicit parts.
    pub fn from_parts(database: VocabularyDatabase, graph: SemanticGraph) -> Self {
        let weights = SemanticWeights::derive(&FateIntensity::default());
        Self {
            database,
            graph,
            weights,
        }
    }

    /// The curated offline lexicon with its semantic graph.
    pub fn curated() -> Self {
        let database = VocabularyDatabase::curated();
        let mut graph = SemanticGraph::new();
        let entries: Vec<&VocabularyEntry> = database.all_words();
        graph.build_from_entries(&entries);
        Self::from_parts(database, graph)
    }

    /// Re-derives selection weights from an intensity profile. Must be
    /// called after the profile changes, before further generation.
    pub fn refresh_weights(&mut self, intensity: &FateIntensity) {
        self.weights = SemanticWeights::derive(intensity);
    }

    pub fn weights(&self) -> &SemanticWeights {
        &self.weights
    }

    pub fn database(&self) -> &VocabularyDatabase {
        &self.database
    }

    /// Mutable access to the vocabulary database — for user exclusions
    /// and dictionary enrichment. Weights need no re-derivation: they
    /// speak to connotation, not to membership.
    pub fn database_mut(&mut self) -> &mut VocabularyDatabase {
        &mut self.database
    }

    pub fn graph(&self) -> &SemanticGraph {
        &self.graph
    }

    /// Picks one word of the given part of speech from the given
    /// candidate categories, weighting categories and connotations by the
    /// current fate-intensity weights. Higher `literary` biases toward
    /// rarer, more complex words; higher `randomness` increasingly
    /// ignores the connotation bias for variety.
    pub fn pick(
        &self,
        categories: &[SemanticCategory],
        pos: PartOfSpeech,
        maximum_complexity: ComplexityLevel,
        literary: f32,
        randomness: f32,
        avoid: &Avoid,
        rng: &mut FateRng,
    ) -> Option<VocabularyEntry> {
        // Candidates are pooled across every listed category, each
        // carrying its category's weight — so a strong category leads
        // without starving its siblings when it happens to be non-empty.
        // A burst of randomness suspends the connotation bias for the
        // whole selection, so the same profile still yields occasional
        // wild choices.
        let bias_active = !rng.chance(randomness * 0.5);
        let mut weighted: Vec<(&VocabularyEntry, f32)> = Vec::new();
        for category in categories {
            let category_weight = self.weights.category_weight(*category);
            let candidates = self.database.matching(
                crate::vocabulary::database::SelectionFilter::new()
                    .in_category(*category)
                    .with_part_of_speech(pos)
                    .with_maximum_complexity(maximum_complexity),
            );
            for entry in candidates {
                let connotation = if bias_active {
                    self.weights.connotation_weight(entry.connotation)
                } else {
                    1.0
                };
                let rarity =
                    1.0 + literary * 0.35 * (entry.complexity as i32 as f32 - 1.0).max(0.0);
                // Freshness: a word already spoken this sentence is all
                // but forbidden; a word of recent decrees is demoted.
                let repetition = match avoid.contains(&entry.word) {
                    Some(true) => 0.05,
                    Some(false) => 0.35,
                    None => 1.0,
                };
                weighted.push((entry, category_weight * connotation * rarity * repetition));
            }
        }

        let chosen = rng.weighted(&weighted)?;
        Some((*chosen).clone())
    }

    /// A database-known synonym of `word` via the semantic graph, if any.
    pub fn synonym_of(&self, word: &str, rng: &mut FateRng) -> Option<String> {
        let known: Vec<String> = self
            .graph
            .synonyms(word)
            .into_iter()
            .filter(|candidate| self.database.get(candidate).is_some())
            .collect();
        rng.choose(&known).cloned()
    }

    /// All database-known related words for `word` (for the explorer UI).
    pub fn related_to(&self, word: &str) -> Vec<String> {
        self.graph
            .related_concepts(word)
            .into_iter()
            .filter(|candidate| self.database.get(candidate).is_some())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fate::FateDimension;

    fn semantics() -> Semantics {
        let mut semantics = Semantics::curated();
        semantics.refresh_weights(&FateIntensity::balanced());
        semantics
    }

    #[test]
    fn pick_returns_a_word_of_the_requested_pos() {
        let mut rng = FateRng::with_seed(11);
        let semantics = semantics();
        for _ in 0..50 {
            let entry = semantics
                .pick(
                    &[SemanticCategory::Fate, SemanticCategory::Time],
                    PartOfSpeech::Noun,
                    ComplexityLevel::Arcane,
                    0.5,
                    0.2,
                    &Avoid::default(),
                    &mut rng,
                )
                .expect("curated lexicon has fate/time nouns");
            assert_eq!(entry.part_of_speech, PartOfSpeech::Noun);
            assert!(
                entry.semantic_category == SemanticCategory::Fate
                    || entry.semantic_category == SemanticCategory::Time
            );
        }
    }

    #[test]
    fn pick_respects_exclusions_and_complexity() {
        let mut semantics = semantics();
        semantics.database.exclude_word("fate");
        let mut rng = FateRng::with_seed(4);
        for _ in 0..50 {
            let entry = semantics
                .pick(
                    &[SemanticCategory::Fate],
                    PartOfSpeech::Noun,
                    ComplexityLevel::Moderate,
                    0.0,
                    0.0,
                    &Avoid::default(),
                    &mut rng,
                )
                .unwrap();
            assert_ne!(entry.word, "fate");
            assert!(entry.complexity <= ComplexityLevel::Moderate);
        }
    }

    #[test]
    fn synonyms_come_from_the_database_only() {
        let mut rng = FateRng::with_seed(2);
        let semantics = semantics();
        for _ in 0..20 {
            let synonym = semantics
                .synonym_of("fate", &mut rng)
                .expect("fate has curated synonyms");
            // The invariant: synonyms resolve to database entries only.
            assert!(
                semantics.database().get(&synonym).is_some(),
                "synonym {synonym} is not in the database"
            );
            assert_ne!(synonym, "fate");
        }
        assert!(semantics.synonym_of("zzzz", &mut rng).is_none());
    }

    #[test]
    fn despairing_weights_skew_selection_toward_dark_connotations() {
        let mut semantics = semantics();
        let mut intensity = FateIntensity::balanced();
        intensity.set_level(FateDimension::Despair, 1.0);
        semantics.refresh_weights(&intensity);

        let mut rng = FateRng::with_seed(9);
        let mut dark = 0;
        for _ in 0..200 {
            let entry = semantics
                .pick(
                    SemanticCategory::thematic_categories(),
                    PartOfSpeech::Noun,
                    ComplexityLevel::Arcane,
                    0.0,
                    0.0,
                    &Avoid::default(),
                    &mut rng,
                )
                .unwrap();
            if matches!(
                entry.connotation,
                crate::vocabulary::Connotation::Melancholic
                    | crate::vocabulary::Connotation::Ominous
            ) {
                dark += 1;
            }
        }
        assert!(
            dark > 100,
            "expected despair to skew dark connotations, got {dark}/200"
        );
    }
}
