use crate::vocabulary::cache::{CachedDictionaryEntry, dictionary_to_vocabulary};
use crate::vocabulary::{SemanticCategory, VocabularyEntry};
use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::Mutex;

#[derive(Debug, Deserialize)]
struct DictionaryApiResponse {
    word: String,
    #[serde(default)]
    phonetics: Vec<ApiPhonetic>,
    #[serde(default)]
    meanings: Vec<ApiMeaning>,
}

#[derive(Debug, Deserialize)]
struct ApiPhonetic {
    text: Option<String>,
    audio: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ApiMeaning {
    #[serde(rename = "partOfSpeech")]
    part_of_speech: String,
    #[serde(default)]
    definitions: Vec<ApiDefinition>,
    #[serde(default)]
    synonyms: Vec<String>,
    #[serde(default)]
    antonyms: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct ApiDefinition {
    definition: String,
    #[serde(default)]
    synonyms: Vec<String>,
    #[serde(default)]
    antonyms: Vec<String>,
    example: Option<String>,
}

/// Dictionary API client with rate limiting and caching
pub struct DictionaryApiClient {
    client: Client,
    cache: Arc<Mutex<Option<crate::vocabulary::cache::VocabularyCache>>>,
    base_url: String,
    rate_limiter: Arc<Mutex<tokio::time::Instant>>,
    min_request_interval: Duration,
}

impl DictionaryApiClient {
    pub fn new() -> Self {
        let client = Client::builder()
            .timeout(Duration::from_secs(10))
            .user_agent("MasterOfFate/0.1.0")
            .build()
            .expect("Failed to create HTTP client");

        Self {
            client,
            cache: Arc::new(Mutex::new(None)),
            base_url: "https://api.dictionaryapi.dev/api/v2/entries/en".to_string(),
            rate_limiter: Arc::new(Mutex::new(tokio::time::Instant::now())),
            min_request_interval: Duration::from_millis(500), // 2 requests per second max
        }
    }

    pub fn with_cache(mut self, cache: crate::vocabulary::cache::VocabularyCache) -> Self {
        self.cache = Arc::new(Mutex::new(Some(cache)));
        self
    }

    /// Points the client at another endpoint — the seam through which
    /// the tests speak to a local oracle instead of the real one.
    pub fn with_base_url(mut self, base_url: impl Into<String>) -> Self {
        self.base_url = base_url.into();
        self
    }

    /// Fetch word definition from dictionary API with caching
    pub async fn fetch(&self, word: &str) -> Result<Option<CachedDictionaryEntry>> {
        let word_lower = word.to_lowercase();

        // Check cache first
        if let Some(cache) = self.cache.lock().await.as_ref()
            && let Some(cached) = cache.get(&word_lower).await
        {
            return Ok(Some(cached));
        }

        // Rate limiting
        self.enforce_rate_limit().await;

        // Fetch from API
        let url = format!("{}/{}", self.base_url, word_lower);
        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            return Ok(None);
        }

        let api_response: Vec<DictionaryApiResponse> = response.json().await?;
        if api_response.is_empty() {
            return Ok(None);
        }

        let entry = &api_response[0];

        // Convert to our cache format, merging meaning-level and
        // definition-level synonym/antonym lists without duplicates.
        let cached_entry = CachedDictionaryEntry {
            word: entry.word.clone(),
            definitions: entry
                .meanings
                .iter()
                .flat_map(|m| {
                    m.definitions
                        .iter()
                        .map(|d| crate::vocabulary::cache::DictionaryDefinition {
                            definition: d.definition.clone(),
                            part_of_speech: m.part_of_speech.clone(),
                            synonyms: merge_unique(d.synonyms.clone(), &m.synonyms),
                            antonyms: merge_unique(d.antonyms.clone(), &m.antonyms),
                            example: d.example.clone(),
                        })
                })
                .collect(),
            phonetics: entry
                .phonetics
                .iter()
                .map(|p| crate::vocabulary::cache::Phonetic {
                    text: p.text.clone(),
                    audio: p.audio.clone(),
                })
                .collect(),
            cached_at: chrono::Utc::now(),
        };

        // Store in cache
        if let Some(cache) = self.cache.lock().await.as_ref() {
            let _ = cache.insert(cached_entry.clone()).await;
        }

        Ok(Some(cached_entry))
    }

    /// Fetch and convert directly to vocabulary entry
    pub async fn fetch_vocabulary(
        &self,
        word: &str,
        category: SemanticCategory,
    ) -> Result<Option<VocabularyEntry>> {
        if let Some(cached) = self.fetch(word).await? {
            Ok(dictionary_to_vocabulary(&cached, category))
        } else {
            Ok(None)
        }
    }

    async fn enforce_rate_limit(&self) {
        let mut last_request = self.rate_limiter.lock().await;
        let elapsed = last_request.elapsed();
        if elapsed < self.min_request_interval {
            tokio::time::sleep(self.min_request_interval - elapsed).await;
        }
        *last_request = tokio::time::Instant::now();
    }

    /// Preload multiple words (for background enrichment)
    pub async fn preload_words(
        &self,
        words: &[&str],
        category: SemanticCategory,
    ) -> Vec<VocabularyEntry> {
        let mut results = Vec::new();
        for word in words {
            if let Ok(Some(entry)) = self.fetch_vocabulary(word, category).await {
                results.push(entry);
            }
        }
        results
    }
}

impl Default for DictionaryApiClient {
    fn default() -> Self {
        Self::new()
    }
}

fn merge_unique(mut primary: Vec<String>, extra: &[String]) -> Vec<String> {
    for item in extra {
        if !primary.iter().any(|existing| existing == item) {
            primary.push(item.clone());
        }
    }
    primary
}

/// The application's single tokio reactor. GPUI's executor is smol-based
/// and has no tokio context, so the reqwest futures are driven by
/// `block_on` from a background thread of the GPUI pool.
pub(crate) fn tokio_runtime() -> &'static tokio::runtime::Runtime {
    static RUNTIME: std::sync::OnceLock<tokio::runtime::Runtime> = std::sync::OnceLock::new();
    RUNTIME.get_or_init(|| tokio::runtime::Runtime::new().expect("tokio reactor"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vocabulary::cache::VocabularyCache;
    use crate::vocabulary::{PartOfSpeech, VocabularySource};
    use std::io::{Read, Write};
    use std::net::TcpListener;
    use std::sync::atomic::{AtomicUsize, Ordering};

    /// A one-word oracle served from `std` primitives: enough HTTP for
    /// reqwest to believe it, and a counter of how many times it was
    /// truly asked.
    fn serve(body: &'static str) -> (String, Arc<AtomicUsize>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        let hits = Arc::new(AtomicUsize::new(0));
        let hits_for_thread = hits.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                hits_for_thread.fetch_add(1, Ordering::SeqCst);
                let mut stream = stream;
                let mut request = [0u8; 1024];
                let _ = stream.read(&mut request);
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\n\
                     Content-Length: {}\r\nConnection: close\r\n\r\n{}",
                    body.len(),
                    body
                );
                let _ = stream.write_all(response.as_bytes());
            }
        });
        (format!("http://{addr}"), hits)
    }

    fn temp_cache_dir(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("mof-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    const BODY: &str = r#"[{"word":"inevitable","phonetics":[],"meanings":[{"partOfSpeech":"adjective","definitions":[{"definition":"impossible to avoid or prevent","synonyms":["unavoidable"],"antonyms":[],"example":"the inevitable end"}],"synonyms":["certain"]}]}]"#;

    #[test]
    fn the_oracle_answers_and_is_not_asked_twice() {
        let (base_url, hits) = serve(BODY);
        let dir = temp_cache_dir("oracle-cache");
        let client = tokio_runtime().block_on(async {
            let cache = VocabularyCache::new(dir.clone(), 30).await.unwrap();
            DictionaryApiClient::new()
                .with_base_url(base_url)
                .with_cache(cache)
        });

        let first = tokio_runtime()
            .block_on(client.fetch("inevitable"))
            .unwrap()
            .unwrap();
        assert_eq!(first.word, "inevitable");
        assert_eq!(
            first.definitions[0].definition,
            "impossible to avoid or prevent"
        );
        assert!(
            first.definitions[0]
                .synonyms
                .contains(&"unavoidable".to_string())
        );
        assert_eq!(
            first.definitions[0].example.as_deref(),
            Some("the inevitable end")
        );

        // The second asking is answered from the cache; the oracle is
        // contacted exactly once.
        let _second = tokio_runtime()
            .block_on(client.fetch("inevitable"))
            .unwrap()
            .unwrap();
        assert_eq!(hits.load(Ordering::SeqCst), 1);

        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn offline_the_hall_stands_alone() {
        // A bound-then-dropped port: guaranteed to refuse connections.
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        drop(listener);

        let client = DictionaryApiClient::new().with_base_url(format!("http://{addr}"));
        let result = tokio_runtime().block_on(client.fetch("doom"));
        assert!(result.is_err(), "a closed gate surfaces as an error");

        // And the hall is unharmed: generation needs no network.
        let mut engine = crate::generator::GenerationEngine::curated();
        let sentence = engine.generate(None);
        assert!(!sentence.text().is_empty());
    }

    #[test]
    fn oracle_answers_become_vocabulary() {
        let cached = CachedDictionaryEntry {
            word: "ruin".to_string(),
            definitions: vec![crate::vocabulary::cache::DictionaryDefinition {
                definition: "a destroyed state".to_string(),
                part_of_speech: "noun".to_string(),
                synonyms: vec!["wreck".to_string()],
                antonyms: vec![],
                example: Some("the ruin of empires".to_string()),
            }],
            phonetics: vec![],
            cached_at: chrono::Utc::now(),
        };
        let entry = dictionary_to_vocabulary(&cached, SemanticCategory::Gothic).unwrap();
        assert_eq!(entry.source, VocabularySource::DictionaryApi);
        assert_eq!(entry.part_of_speech, PartOfSpeech::Noun);
        assert_eq!(entry.synonyms, vec!["wreck".to_string()]);
        assert_eq!(entry.example_usage.as_deref(), Some("the ruin of empires"));
    }

    #[test]
    fn stale_answers_are_swept_from_the_cache() {
        let dir = temp_cache_dir("oracle-expiry");
        tokio_runtime().block_on(async {
            let cache = VocabularyCache::new(dir.clone(), 30).await.unwrap();
            let mut stale = CachedDictionaryEntry {
                word: "old".to_string(),
                definitions: vec![],
                phonetics: vec![],
                cached_at: chrono::Utc::now() - chrono::Duration::days(40),
            };
            cache.insert(stale.clone()).await.unwrap();
            stale.word = "fresh".to_string();
            stale.cached_at = chrono::Utc::now();
            cache.insert(stale).await.unwrap();

            let removed = cache.cleanup_expired().await.unwrap();
            assert_eq!(removed, 1);
            assert!(cache.get("old").await.is_none());
            assert!(cache.get("fresh").await.is_some());
        });
        let _ = std::fs::remove_dir_all(&dir);
    }
}
