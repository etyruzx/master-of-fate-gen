use crate::vocabulary::semantic_graph::SemanticGraph;
use crate::vocabulary::{
    ComplexityLevel, Connotation, PartOfSpeech, SemanticCategory, VocabularyEntry,
};
use rand::Rng;
use std::collections::HashMap;

/// Chooses replacements using grammatical and semantic metadata.
#[derive(Debug, Clone, Default)]
pub struct SynonymManager {
    entries: HashMap<String, EntrySemantics>,
    semantic_graph: SemanticGraph,
}

#[derive(Debug, Clone, Copy)]
struct EntrySemantics {
    part_of_speech: PartOfSpeech,
    connotation: Connotation,
    complexity: ComplexityLevel,
}

impl SynonymManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn build_from_entries(&mut self, entries: &[&VocabularyEntry]) {
        self.entries.clear();
        self.semantic_graph = SemanticGraph::new();
        self.semantic_graph.build_from_entries(entries);
        self.entries.extend(entries.iter().map(|entry| {
            (
                entry.word.to_lowercase(),
                EntrySemantics {
                    part_of_speech: entry.part_of_speech,
                    connotation: entry.connotation,
                    complexity: entry.complexity,
                },
            )
        }));
    }

    /// Returns ranked replacements that satisfy all requested constraints.
    pub fn get_contextual_synonyms(
        &self,
        word: &str,
        target_pos: PartOfSpeech,
        target_connotation: Option<Connotation>,
        max_complexity: ComplexityLevel,
        count: usize,
    ) -> Vec<String> {
        let word = word.to_lowercase();
        let Some(source) = self.entries.get(&word) else {
            return Vec::new();
        };
        let mut candidates: Vec<_> = self
            .semantic_graph
            .synonyms(&word)
            .into_iter()
            .chain(self.semantic_graph.related_concepts(&word))
            .filter(|candidate| candidate != &word)
            .filter_map(|candidate| {
                let semantics = self.entries.get(&candidate)?;
                if semantics.part_of_speech != target_pos || semantics.complexity > max_complexity {
                    return None;
                }
                let connotation_score = match target_connotation {
                    Some(target) if target == semantics.connotation => 3,
                    Some(Connotation::Neutral) | None => 1,
                    _ => 0,
                };
                let complexity_distance = source.complexity as i32 - semantics.complexity as i32;
                Some((
                    candidate,
                    connotation_score * 10 - complexity_distance.abs(),
                ))
            })
            .collect();

        candidates.sort_by(|(word_a, score_a), (word_b, score_b)| {
            score_b.cmp(score_a).then_with(|| word_a.cmp(word_b))
        });
        candidates.dedup_by(|(word_a, _), (word_b, _)| word_a == word_b);
        candidates
            .into_iter()
            .take(count)
            .map(|(candidate, _)| candidate)
            .collect()
    }

    /// Selects randomly among the best-ranked candidates for variety without
    /// falling back to a grammatically incompatible word.
    pub fn get_best_replacement(
        &self,
        word: &str,
        target_pos: PartOfSpeech,
        target_connotation: Option<Connotation>,
        max_complexity: ComplexityLevel,
        rng: &mut impl Rng,
    ) -> Option<String> {
        let synonyms =
            self.get_contextual_synonyms(word, target_pos, target_connotation, max_complexity, 5);
        if synonyms.is_empty() {
            None
        } else {
            let candidate_pool = synonyms.len().min(3);
            Some(synonyms[rng.gen_range(0..candidate_pool)].clone())
        }
    }

    /// Finds a word in the target category connected by a short semantic path.
    pub fn find_metaphorical_substitution(
        &self,
        word: &str,
        target_category: SemanticCategory,
    ) -> Option<String> {
        self.semantic_graph
            .words_in_category(target_category)
            .into_iter()
            .filter_map(|target| self.semantic_graph.find_connection(word, &target))
            .filter(|path| (3..=5).contains(&path.len()))
            .min_by_key(Vec::len)
            .map(|path| path[path.len() / 2].clone())
    }

    pub fn semantic_graph(&self) -> &SemanticGraph {
        &self.semantic_graph
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vocabulary::{GrammaticalMetadata, VocabularySource};
    use rand::{SeedableRng, rngs::StdRng};

    fn entry(
        word: &str,
        part_of_speech: PartOfSpeech,
        connotation: Connotation,
        synonyms: &[&str],
    ) -> VocabularyEntry {
        VocabularyEntry {
            word: word.into(),
            part_of_speech,
            definition: format!("Definition of {word}"),
            semantic_category: SemanticCategory::Fate,
            synonyms: synonyms.iter().map(|word| (*word).into()).collect(),
            antonyms: Vec::new(),
            connotation,
            complexity: ComplexityLevel::Moderate,
            example_usage: None,
            grammatical_metadata: GrammaticalMetadata::default(),
            source: VocabularySource::Local,
        }
    }

    #[test]
    fn replacements_respect_grammatical_constraints() {
        let entries = vec![
            entry(
                "fate",
                PartOfSpeech::Noun,
                Connotation::Ominous,
                &["destiny", "defiant"],
            ),
            entry(
                "destiny",
                PartOfSpeech::Noun,
                Connotation::Ominous,
                &["fate"],
            ),
            entry(
                "defiant",
                PartOfSpeech::Adjective,
                Connotation::Ominous,
                &[],
            ),
        ];
        let refs: Vec<_> = entries.iter().collect();
        let mut manager = SynonymManager::new();
        manager.build_from_entries(&refs);

        let replacement = manager.get_best_replacement(
            "fate",
            PartOfSpeech::Noun,
            Some(Connotation::Ominous),
            ComplexityLevel::Arcane,
            &mut StdRng::seed_from_u64(7),
        );
        assert_eq!(replacement.as_deref(), Some("destiny"));
        // The adjective candidate is grammatically compatible; the noun is not.
        assert_eq!(
            manager.get_contextual_synonyms(
                "fate",
                PartOfSpeech::Adjective,
                None,
                ComplexityLevel::Arcane,
                5,
            ),
            vec!["defiant"]
        );
    }
}
