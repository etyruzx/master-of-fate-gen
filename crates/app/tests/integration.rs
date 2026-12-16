//! The binding ritual: generation, the ledger, the reopen, the
//! favorites, and the exports — exercised as one unbroken chain.

use std::fs;
use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use master_of_fate::fate::FateIntensity;
use master_of_fate::generator::{FateRng, GenerationEngine, GenerationSettings, GenerationStyle};
use master_of_fate::storage::{Store, export_filename, export_markdown, export_text};

/// A unique scratch directory for one test run, so parallel tests and
/// successive runs never trample one another's ledgers.
fn scratch_dir(name: &str) -> PathBuf {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("clock runs forward")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("mof-it-{name}-{stamp}"));
    fs::create_dir_all(&dir).expect("scratch directory created");
    dir
}

#[test]
fn the_whole_arc_from_utterance_to_grimoire() {
    let scratch = scratch_dir("full-arc");
    let ledger_path = scratch.join("ledger.db");

    // 1. Twenty-five sentences are generated across every style.
    let mut engine = GenerationEngine::new(
        master_of_fate::generator::Semantics::curated(),
        FateIntensity::balanced(),
        GenerationSettings::default(),
        FateRng::with_seed(0xFA_7E),
    );

    let styles = [
        GenerationStyle::Philosophical,
        GenerationStyle::Poetic,
        GenerationStyle::Existential,
        GenerationStyle::Gothic,
        GenerationStyle::Cosmic,
        GenerationStyle::Fatalistic,
        GenerationStyle::Literary,
    ];

    let mut ids = Vec::new();
    {
        let store = Store::open(&ledger_path).expect("the ledger opens");
        for index in 0..25 {
            let sentence = engine.generate(Some(styles[index % styles.len()]));
            let text = sentence.text().to_string();
            assert!(!text.trim().is_empty(), "sentence {index} is empty");
            let id = store
                .record_sentence(
                    &text,
                    sentence.style().name(),
                    sentence.template_name(),
                    sentence.intensity(),
                )
                .expect("sentence inscribed");
            ids.push((id, text));
        }
        assert_eq!(store.sentence_count().expect("count"), 25);
    }

    // 2. The ledger is closed and reopened; everything survives.
    let reopened = Store::open(&ledger_path).expect("the ledger reopens");
    let history = reopened.history(60).expect("history recalled");
    assert_eq!(history.len(), 25, "every utterance survived the reopen");
    for (id, text) in &ids {
        let record = history
            .iter()
            .find(|record| record.id == *id)
            .unwrap_or_else(|| panic!("row {id} missing after reopen"));
        assert_eq!(&record.text, text, "row {id} changed across the reopen");
        assert!(!record.favorite, "nothing is held dear yet");
    }

    // 3. Favorites: two rows are marked; only those return.
    let (first_id, _) = ids[3];
    let (second_id, _) = ids[17];
    assert!(reopened.toggle_favorite(first_id).expect("favorite set"));
    assert!(reopened.toggle_favorite(second_id).expect("favorite set"));
    assert_eq!(reopened.is_favorite(first_id).expect("favorite read"), true);
    let held_dear = reopened.favorites().expect("favorites recalled");
    assert_eq!(held_dear.len(), 2, "exactly two sentences are held dear");

    // 4. Toggling again unmarks a favorite.
    assert!(!reopened.toggle_favorite(first_id).expect("favorite unset"));
    assert_eq!(reopened.favorites().expect("favorites recalled").len(), 1);

    // 5. Exports: both formats leave well-formed files on disk.
    let records = reopened.history(60).expect("history for export");
    let text_path = scratch.join(export_filename("chronicle", "txt"));
    let markdown_path = scratch.join(export_filename("grimoire", "md"));
    let text_count = export_text(&text_path, &records).expect("text export");
    let markdown_count = export_markdown(&markdown_path, &records).expect("markdown export");
    assert_eq!(text_count, 25);
    assert_eq!(markdown_count, 25);

    let text_body = fs::read_to_string(&text_path).expect("text export read");
    assert_eq!(
        text_body.lines().count(),
        25,
        "the plain export is one line per sentence"
    );

    let markdown_body = fs::read_to_string(&markdown_path).expect("markdown export read");
    assert!(markdown_body.starts_with("# Master of Fate"));
    assert!(markdown_body.contains("## Held Dear"));
    assert!(markdown_body.contains("## The Chronicle"));
    assert!(
        markdown_body
            .lines()
            .filter(|l| l.starts_with("> "))
            .count()
            == 1,
        "the single remaining favorite is quoted under Held Dear"
    );

    // 6. Forgetting everything empties the ledger — and cascades.
    let forgotten = reopened.clear_history().expect("history cleared");
    assert_eq!(forgotten, 25);
    assert_eq!(reopened.history(60).expect("empty history").len(), 0);
    assert_eq!(reopened.favorites().expect("no favorites").len(), 0);

    fs::remove_dir_all(&scratch).ok();
}

#[test]
fn preferences_survive_the_reopen_as_well() {
    let scratch = scratch_dir("prefs");
    let store = Store::open(&scratch.join("ledger.db")).expect("the ledger opens");

    let intensity = FateIntensity::balanced();
    store
        .save_setting(master_of_fate::storage::keys::INTENSITY, &intensity)
        .expect("intensity saved");
    store
        .save_setting(master_of_fate::storage::keys::STYLE, &"Gothic".to_string())
        .expect("style saved");

    let reopened = Store::open(&scratch.join("ledger.db")).expect("the ledger reopens");
    let restored: Option<FateIntensity> = reopened
        .load_setting(master_of_fate::storage::keys::INTENSITY)
        .expect("intensity read");
    assert_eq!(restored, Some(intensity));
    let style: Option<String> = reopened
        .load_setting(master_of_fate::storage::keys::STYLE)
        .expect("style read");
    assert_eq!(style, Some("Gothic".to_string()));

    fs::remove_dir_all(&scratch).ok();
}
