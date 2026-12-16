//! The weighing of the scales: performance bounds, generous enough to
//! hold on modest hardware, strict enough to catch a collapse.

use std::time::{Duration, Instant};

use master_of_fate::fate::FateIntensity;
use master_of_fate::generator::{FateRng, GenerationEngine, GenerationSettings, GenerationStyle};
use master_of_fate::storage::Store;

const THOUSAND_GENERATIONS_BUDGET: Duration = Duration::from_secs(30);
const FIVE_HUNDRED_INSCRIPTIONS_BUDGET: Duration = Duration::from_secs(15);

#[test]
fn a_thousand_sentences_in_reasonable_time() {
    let mut engine = GenerationEngine::new(
        master_of_fate::generator::Semantics::curated(),
        FateIntensity::balanced(),
        GenerationSettings::default(),
        FateRng::with_seed(0xB0_0C),
    );

    let styles = [
        GenerationStyle::Philosophical,
        GenerationStyle::Poetic,
        GenerationStyle::Gothic,
        GenerationStyle::Cosmic,
    ];

    let started = Instant::now();
    let mut longest = Duration::ZERO;
    for index in 0..1_000 {
        let tick = Instant::now();
        let sentence = engine.generate(Some(styles[index % styles.len()]));
        longest = longest.max(tick.elapsed());
        assert!(!sentence.text().trim().is_empty(), "sentence {index} empty");
    }
    let total = started.elapsed();

    assert!(
        total <= THOUSAND_GENERATIONS_BUDGET,
        "1000 generations took {total:?}, beyond the {THOUSAND_GENERATIONS_BUDGET:?} budget"
    );
    assert!(
        longest <= Duration::from_millis(250),
        "one generation stalled the hall for {longest:?}"
    );
}

#[test]
fn five_hundred_inscriptions_at_the_ledger_stay_swift() {
    let store = Store::open_in_memory().expect("the ledger opens");
    let intensity = FateIntensity::balanced();

    let started = Instant::now();
    for index in 0..500 {
        store
            .record_sentence(
                &format!("Sentence the {index}, weighed and found heavy."),
                "Gothic",
                "test-template",
                &intensity,
            )
            .expect("sentence inscribed");
    }
    let recording = started.elapsed();

    let started = Instant::now();
    let history = store.history(500).expect("history recalled");
    let reading = started.elapsed();

    assert_eq!(history.len(), 500);

    let total = recording + reading;
    assert!(
        total <= FIVE_HUNDRED_INSCRIPTIONS_BUDGET,
        "500 inscriptions and a recall took {total:?}, beyond the {FIVE_HUNDRED_INSCRIPTIONS_BUDGET:?} budget"
    );

    // A single recall should be all but instantaneous; the ledger is
    // indexed, and anything over a tenth of a second means decay.
    assert!(
        reading <= Duration::from_millis(100),
        "recalling 500 rows took {reading:?}"
    );
}
