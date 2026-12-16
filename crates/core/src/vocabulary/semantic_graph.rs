use crate::vocabulary::{SemanticCategory, VocabularyEntry};
use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};

/// Directed semantic relationships between known vocabulary entries.
#[derive(Debug, Clone, Default)]
pub struct SemanticGraph {
    nodes: HashMap<String, SemanticNode>,
    by_category: HashMap<SemanticCategory, BTreeSet<String>>,
}

#[derive(Debug, Clone, Default)]
struct SemanticNode {
    relations: BTreeMap<SemanticRelation, BTreeSet<String>>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum SemanticRelation {
    Synonym,
    Antonym,
    Hypernym,
    Hyponym,
    Related,
    Causes,
    Implies,
    Embodies,
}

impl SemanticRelation {
    fn inverse(self) -> Self {
        match self {
            Self::Synonym => Self::Synonym,
            Self::Antonym => Self::Antonym,
            Self::Hypernym => Self::Hyponym,
            Self::Hyponym => Self::Hypernym,
            Self::Related => Self::Related,
            Self::Causes => Self::Implies,
            Self::Implies => Self::Causes,
            Self::Embodies => Self::Related,
        }
    }
}

impl SemanticGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn add_word(&mut self, word: &str, category: SemanticCategory) {
        let word = word.to_lowercase();
        self.nodes.entry(word.clone()).or_default();
        self.by_category.entry(category).or_default().insert(word);
    }

    /// Adds a bidirectional relation. Unknown words are ignored deliberately:
    /// graph traversal must never return a word absent from the database.
    pub fn add_relation(&mut self, from: &str, to: &str, relation: SemanticRelation) {
        let from = from.to_lowercase();
        let to = to.to_lowercase();
        if from == to || !self.nodes.contains_key(&from) || !self.nodes.contains_key(&to) {
            return;
        }

        self.nodes
            .get_mut(&from)
            .expect("source node was checked above")
            .relations
            .entry(relation)
            .or_default()
            .insert(to.clone());
        self.nodes
            .get_mut(&to)
            .expect("target node was checked above")
            .relations
            .entry(relation.inverse())
            .or_default()
            .insert(from);
    }

    pub fn synonyms(&self, word: &str) -> Vec<String> {
        self.related_words(word, SemanticRelation::Synonym)
    }

    pub fn antonyms(&self, word: &str) -> Vec<String> {
        self.related_words(word, SemanticRelation::Antonym)
    }

    pub fn related_concepts(&self, word: &str) -> Vec<String> {
        let Some(node) = self.nodes.get(&word.to_lowercase()) else {
            return Vec::new();
        };

        node.relations
            .iter()
            .filter(|(relation, _)| {
                matches!(
                    relation,
                    SemanticRelation::Synonym
                        | SemanticRelation::Hyponym
                        | SemanticRelation::Related
                        | SemanticRelation::Embodies
                )
            })
            .flat_map(|(_, words)| words.iter().cloned())
            .collect()
    }

    pub fn broader_concepts(&self, word: &str) -> Vec<String> {
        self.related_words(word, SemanticRelation::Hypernym)
    }

    pub fn narrower_concepts(&self, word: &str) -> Vec<String> {
        self.related_words(word, SemanticRelation::Hyponym)
    }

    fn related_words(&self, word: &str, relation: SemanticRelation) -> Vec<String> {
        self.nodes
            .get(&word.to_lowercase())
            .and_then(|node| node.relations.get(&relation))
            .map(|words| words.iter().cloned().collect())
            .unwrap_or_default()
    }

    /// Finds a shortest semantic path, including both endpoints.
    pub fn find_connection(&self, from: &str, to: &str) -> Option<Vec<String>> {
        let from = from.to_lowercase();
        let to = to.to_lowercase();
        if !self.nodes.contains_key(&from) || !self.nodes.contains_key(&to) {
            return None;
        }
        if from == to {
            return Some(vec![from]);
        }

        let mut queue = VecDeque::from([from.clone()]);
        let mut parents = HashMap::from([(from.clone(), None)]);
        while let Some(current) = queue.pop_front() {
            let node = self.nodes.get(&current)?;
            for next in node.relations.values().flatten() {
                if parents.contains_key(next) {
                    continue;
                }
                parents.insert(next.clone(), Some(current.clone()));
                if *next == to {
                    let mut path = vec![to];
                    let mut cursor = current;
                    loop {
                        path.push(cursor.clone());
                        match parents.get(&cursor).and_then(Option::as_ref) {
                            Some(parent) => cursor = parent.clone(),
                            None => break,
                        }
                    }
                    path.reverse();
                    return Some(path);
                }
                queue.push_back(next.clone());
            }
        }
        None
    }

    pub fn words_in_category(&self, category: SemanticCategory) -> Vec<String> {
        self.by_category
            .get(&category)
            .map(|words| words.iter().cloned().collect())
            .unwrap_or_default()
    }

    pub fn build_from_entries(&mut self, entries: &[&VocabularyEntry]) {
        for entry in entries {
            self.add_word(&entry.word, entry.semantic_category);
        }
        for entry in entries {
            for synonym in &entry.synonyms {
                self.add_relation(&entry.word, synonym, SemanticRelation::Synonym);
            }
            for antonym in &entry.antonyms {
                self.add_relation(&entry.word, antonym, SemanticRelation::Antonym);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relations_are_bidirectional_and_paths_include_endpoints() {
        let mut graph = SemanticGraph::new();
        graph.add_word("fate", SemanticCategory::Fate);
        graph.add_word("destiny", SemanticCategory::Fate);
        graph.add_word("providence", SemanticCategory::Fate);
        graph.add_relation("fate", "destiny", SemanticRelation::Synonym);
        graph.add_relation("destiny", "providence", SemanticRelation::Related);

        assert_eq!(graph.synonyms("destiny"), vec!["fate"]);
        assert_eq!(
            graph.find_connection("fate", "providence"),
            Some(vec!["fate".into(), "destiny".into(), "providence".into()])
        );
        assert_eq!(graph.find_connection("fate", "unknown"), None);
    }

    #[test]
    fn unknown_relations_do_not_create_phantom_words() {
        let mut graph = SemanticGraph::new();
        graph.add_word("fate", SemanticCategory::Fate);
        graph.add_relation("fate", "not-in-the-database", SemanticRelation::Synonym);
        assert!(graph.synonyms("fate").is_empty());
    }
}
