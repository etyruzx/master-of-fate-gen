use super::curated::curated_entries;
use crate::vocabulary::{
    ComplexityLevel, PartOfSpeech, SemanticCategory, VocabularyEntry, VocabularyProvider,
};
use rand::Rng;
use std::collections::{HashMap, HashSet};

/// In-memory vocabulary with indexes for fast, constrained selection.
#[derive(Debug, Clone, Default)]
pub struct VocabularyDatabase {
    entries: HashMap<String, VocabularyEntry>,
    by_category: HashMap<SemanticCategory, Vec<String>>,
    by_part_of_speech: HashMap<PartOfSpeech, Vec<String>>,
    excluded_words: HashSet<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct SelectionFilter {
    pub category: Option<SemanticCategory>,
    pub part_of_speech: Option<PartOfSpeech>,
    pub maximum_complexity: ComplexityLevel,
}

impl SelectionFilter {
    pub fn new() -> Self {
        Self {
            category: None,
            part_of_speech: None,
            maximum_complexity: ComplexityLevel::Arcane,
        }
    }

    pub fn in_category(mut self, category: SemanticCategory) -> Self {
        self.category = Some(category);
        self
    }

    pub fn with_part_of_speech(mut self, part_of_speech: PartOfSpeech) -> Self {
        self.part_of_speech = Some(part_of_speech);
        self
    }

    pub fn with_maximum_complexity(mut self, maximum_complexity: ComplexityLevel) -> Self {
        self.maximum_complexity = maximum_complexity;
        self
    }
}

impl Default for SelectionFilter {
    fn default() -> Self {
        Self::new()
    }
}

impl VocabularyDatabase {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn curated() -> Self {
        let mut database = Self::new();
        for entry in curated_entries() {
            database.add_entry(entry);
        }
        database
    }

    pub fn add_entry(&mut self, mut entry: VocabularyEntry) {
        let key = entry.word.trim().to_lowercase();
        assert!(!key.is_empty(), "vocabulary words cannot be empty");
        entry.word = key.clone();

        if let Some(previous) = self.entries.insert(key.clone(), entry.clone()) {
            Self::remove_from_index(&mut self.by_category, previous.semantic_category, &key);
            Self::remove_from_index(&mut self.by_part_of_speech, previous.part_of_speech, &key);
        }

        self.by_category
            .entry(entry.semantic_category)
            .or_default()
            .push(key.clone());
        self.by_part_of_speech
            .entry(entry.part_of_speech)
            .or_default()
            .push(key);
    }

    fn remove_from_index<K: Eq + std::hash::Hash>(
        index: &mut HashMap<K, Vec<String>>,
        key: K,
        word: &str,
    ) {
        if let Some(words) = index.get_mut(&key) {
            words.retain(|candidate| candidate != word);
        }
    }

    pub fn get(&self, word: &str) -> Option<&VocabularyEntry> {
        self.entries.get(&word.trim().to_lowercase())
    }

    pub fn matching(&self, filter: SelectionFilter) -> Vec<&VocabularyEntry> {
        let candidates: Box<dyn Iterator<Item = &String>> =
            match (filter.category, filter.part_of_speech) {
                (Some(category), _) => Box::new(
                    self.by_category
                        .get(&category)
                        .into_iter()
                        .flat_map(|words| words.iter()),
                ),
                (None, Some(part_of_speech)) => Box::new(
                    self.by_part_of_speech
                        .get(&part_of_speech)
                        .into_iter()
                        .flat_map(|words| words.iter()),
                ),
                (None, None) => Box::new(self.entries.keys()),
            };

        let mut matches: Vec<_> = candidates
            .filter_map(|word| self.entries.get(word))
            .filter(|entry| !self.excluded_words.contains(&entry.word))
            .filter(|entry| {
                filter
                    .part_of_speech
                    .is_none_or(|pos| entry.part_of_speech == pos)
            })
            .filter(|entry| entry.complexity <= filter.maximum_complexity)
            .collect();
        matches.sort_by(|a, b| a.word.cmp(&b.word));
        matches
    }

    pub fn select_random(
        &self,
        filter: SelectionFilter,
        rng: &mut impl Rng,
    ) -> Option<&VocabularyEntry> {
        let matches = self.matching(filter);
        if matches.is_empty() {
            None
        } else {
            Some(matches[rng.gen_range(0..matches.len())])
        }
    }

    pub fn get_random_by_category(
        &self,
        category: SemanticCategory,
        complexity_max: Option<ComplexityLevel>,
        rng: &mut impl Rng,
    ) -> Option<&VocabularyEntry> {
        self.select_random(
            SelectionFilter::new()
                .in_category(category)
                .with_maximum_complexity(complexity_max.unwrap_or(ComplexityLevel::Arcane)),
            rng,
        )
    }

    pub fn get_random_by_pos(
        &self,
        pos: PartOfSpeech,
        complexity_max: Option<ComplexityLevel>,
        rng: &mut impl Rng,
    ) -> Option<&VocabularyEntry> {
        self.select_random(
            SelectionFilter::new()
                .with_part_of_speech(pos)
                .with_maximum_complexity(complexity_max.unwrap_or(ComplexityLevel::Arcane)),
            rng,
        )
    }

    pub fn exclude_word(&mut self, word: &str) {
        self.excluded_words.insert(word.trim().to_lowercase());
    }

    pub fn include_word(&mut self, word: &str) {
        self.excluded_words.remove(&word.trim().to_lowercase());
    }

    pub fn is_excluded(&self, word: &str) -> bool {
        self.excluded_words.contains(&word.trim().to_lowercase())
    }

    pub fn excluded_words(&self) -> impl Iterator<Item = &str> {
        self.excluded_words.iter().map(String::as_str)
    }

    pub fn search(&self, query: &str, limit: usize) -> Vec<&VocabularyEntry> {
        let query = query.trim().to_lowercase();
        self.entries
            .values()
            .filter(|entry| {
                query.is_empty()
                    || entry.word.contains(&query)
                    || entry.definition.to_lowercase().contains(&query)
            })
            .take(limit)
            .collect()
    }

    pub fn all_words(&self) -> Vec<&VocabularyEntry> {
        let mut entries: Vec<_> = self.entries.values().collect();
        entries.sort_by(|a, b| a.word.cmp(&b.word));
        entries
    }

    pub fn count(&self) -> usize {
        self.entries.len()
    }
}

impl VocabularyProvider for VocabularyDatabase {
    fn get_entry(&self, word: &str) -> Option<VocabularyEntry> {
        self.get(word).cloned()
    }

    fn search(&self, query: &str, limit: usize) -> Vec<VocabularyEntry> {
        VocabularyDatabase::search(self, query, limit)
            .into_iter()
            .cloned()
            .collect()
    }

    fn get_random(
        &self,
        category: Option<SemanticCategory>,
        pos: Option<PartOfSpeech>,
    ) -> Option<VocabularyEntry> {
        let mut filter = SelectionFilter::new();
        filter.category = category;
        filter.part_of_speech = pos;
        self.select_random(filter, &mut rand::thread_rng()).cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::{SeedableRng, rngs::StdRng};

    #[test]
    fn curated_database_covers_every_thematic_category() {
        let database = VocabularyDatabase::curated();
        assert!(database.count() >= 80);
        for category in SemanticCategory::thematic_categories() {
            assert!(
                !database
                    .matching(SelectionFilter::new().in_category(*category))
                    .is_empty(),
                "missing category {category}"
            );
        }
    }

    #[test]
    fn replacing_an_entry_does_not_leave_stale_index_entries() {
        let mut database = VocabularyDatabase::curated();
        let mut replacement = database.get("fate").unwrap().clone();
        replacement.semantic_category = SemanticCategory::Existence;
        database.add_entry(replacement);

        assert_eq!(database.count(), database.all_words().len());
        assert!(
            database
                .matching(SelectionFilter::new().in_category(SemanticCategory::Fate))
                .iter()
                .all(|entry| entry.word != "fate")
        );
        assert!(database.get("FATE").is_some());
    }

    #[test]
    fn exclusions_and_complexity_are_enforced() {
        let mut database = VocabularyDatabase::curated();
        database.exclude_word("Destiny");
        let mut rng = StdRng::seed_from_u64(19);
        for _ in 0..100 {
            let entry = database
                .select_random(
                    SelectionFilter::new()
                        .in_category(SemanticCategory::Fate)
                        .with_part_of_speech(PartOfSpeech::Noun)
                        .with_maximum_complexity(ComplexityLevel::Moderate),
                    &mut rng,
                )
                .unwrap();
            assert_ne!(entry.word, "destiny");
            assert!(entry.complexity <= ComplexityLevel::Moderate);
            assert_eq!(entry.part_of_speech, PartOfSpeech::Noun);
        }
    }
}
