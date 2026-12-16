//! The root view: the central sentence displayed as an inscription,
//! with generation controls — or one of the ledger's panels — beneath it.

use gpui::{
    App, ClipboardItem, Context, Div, FontWeight, IntoElement, ParentElement, Render, SharedString,
    Styled, Window, div, px, relative,
};

use super::atmosphere::atmosphere;
use super::controls::{StepHandler, fate_slider, gothic_button, primary_button};
use super::history_view::history_panel;
use super::sentence_view::{Inscription, inscription_element, text_size_for};
use super::settings_view::settings_panel;
use super::theme;
use super::vocabulary_view::{vocabulary_panel, word_of_the_day};
use crate::fate::{FateDimension, FateIntensity};
use crate::generator::{GenerationEngine, GenerationSettings, GenerationStyle, SentenceLength};
use crate::storage::keys;
use crate::storage::{SentenceRecord, Store, export_filename, export_markdown, export_text};
use crate::vocabulary::SemanticCategory;
use crate::vocabulary::cache::dictionary_to_vocabulary;

/// The overlays that may take the place of the dials beneath the
/// inscription. The sentence itself always remains on stage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Panel {
    History,
    Lexicon,
    Settings,
}

/// Prepares the dictionary-API oracle: a client whose answers are cached
/// on disk beside the ledger. Failure merely silences the oracle — the
/// hall itself never depends on the network.
fn build_oracle() -> Option<std::sync::Arc<crate::vocabulary::dictionary_api::DictionaryApiClient>>
{
    use std::sync::Arc;

    use crate::vocabulary::cache::VocabularyCache;
    use crate::vocabulary::dictionary_api::{DictionaryApiClient, tokio_runtime};

    let cache_dir = Store::default_path().parent()?.join("dictionary");
    let cache = tokio_runtime()
        .block_on(VocabularyCache::new(cache_dir, 30))
        .ok()?;
    Some(Arc::new(DictionaryApiClient::new().with_cache(cache)))
}

/// Application state and root layout.
pub struct MainView {
    pub(crate) engine: GenerationEngine,
    current_style: Option<GenerationStyle>,
    inscription: Inscription,
    subtext: SharedString,
    /// Incremented per generation; keys the reveal animation restart.
    generation: usize,
    /// The persistent ledger, when it could be opened.
    ledger: Option<Store>,
    /// The ledger row of the sentence on stage, if it was recorded.
    current_record: Option<i64>,
    /// Whether the sentence on stage is held dear.
    current_favorite: bool,
    /// Which overlay, if any, currently occupies the controls area.
    active_panel: Option<Panel>,
    /// Recent history, kept so the panel can render without re-querying.
    pub(crate) history_cache: Vec<SentenceRecord>,
    /// The lexicon's category filter; `None` shows every word.
    pub(crate) vocab_category: Option<SemanticCategory>,
    /// The dictionary-API oracle, when its cache could be opened.
    dictionary: Option<std::sync::Arc<crate::vocabulary::dictionary_api::DictionaryApiClient>>,
    /// Whether an oracle consultation is in flight.
    pub(crate) oracle_busy: bool,
    /// What the oracle last said, if anything.
    pub(crate) oracle_line: Option<SharedString>,
}

impl Default for MainView {
    fn default() -> Self {
        Self::new()
    }
}

impl MainView {
    pub fn new() -> Self {
        let mut engine = GenerationEngine::curated();
        let ledger = Store::open(&Store::default_path()).ok();

        let mut current_style = None;
        let mut history_cache = Vec::new();
        if let Some(store) = &ledger {
            // Standing wishes are restored before the first utterance.
            if let Some(intensity) = store
                .load_setting::<FateIntensity>(keys::INTENSITY)
                .ok()
                .flatten()
            {
                engine.set_intensity(intensity);
            }
            if let Some(style) = store
                .load_setting::<Option<GenerationStyle>>(keys::STYLE)
                .ok()
                .flatten()
                .flatten()
            {
                current_style = Some(style);
            }
            if let Some(settings) = store
                .load_setting::<GenerationSettings>(keys::GENERATION)
                .ok()
                .flatten()
            {
                engine.set_settings(settings);
            }
            history_cache = store.history(60).unwrap_or_default();
            // Words banished in past sessions return to their exile.
            for word in store
                .load_setting::<Vec<String>>(keys::EXCLUDED)
                .ok()
                .flatten()
                .unwrap_or_default()
            {
                engine.exclude_word(&word);
            }
            // Words the oracle once admitted rejoin the living lexicon.
            for entry in store
                .load_setting::<Vec<crate::vocabulary::VocabularyEntry>>(keys::ENRICHED)
                .ok()
                .flatten()
                .unwrap_or_default()
            {
                engine.enrich(entry);
            }
        }

        let dictionary = build_oracle();

        Self {
            engine,
            current_style,
            inscription: Inscription {
                text: "I am not the master of fate. I am merely a fragment of its inevitable \
                       design."
                    .into(),
                segments: Vec::new(),
            },
            subtext: "Press Generate to consult the engine.".into(),
            generation: 0,
            ledger,
            current_record: None,
            current_favorite: false,
            active_panel: None,
            history_cache,
            vocab_category: None,
            dictionary,
            oracle_busy: false,
            oracle_line: None,
        }
    }

    /// Generates a sentence under the current profile and style.
    fn generate(&mut self, cx: &mut Context<Self>) {
        let generated = self.engine.generate(self.current_style);
        self.inscription = Inscription::from_tokens(generated.tokens());
        self.generation += 1;
        self.subtext = format!(
            "{} · {} · {}",
            generated.template_name(),
            generated.style().name(),
            generated.intensity().characterization(),
        )
        .into();
        self.record_generation(&generated);
        cx.notify();
    }

    /// Inscribes a freshly generated sentence into the ledger.
    fn record_generation(&mut self, generated: &crate::generator::GeneratedSentence) {
        let Some(store) = &self.ledger else { return };
        match store.record_sentence(
            self.inscription.text.as_str(),
            generated.style().name(),
            generated.template_name(),
            generated.intensity(),
        ) {
            Ok(id) => {
                self.current_record = Some(id);
                self.current_favorite = false;
            }
            Err(_) => self.current_record = None,
        }
        self.refresh_history();
    }

    /// Copies arbitrary text to the clipboard, deferred out of the input
    /// dispatch: the Win32 clipboard calls pump sent messages, and doing
    /// that while GPUI still holds the dispatch's App borrow collides
    /// with the platform's WM_NCHITTEST handler (`RefCell already
    /// borrowed`).
    fn copy_text(&mut self, text: String, window: &mut Window, cx: &mut Context<Self>) {
        window.defer(cx, move |_window, cx| {
            cx.write_to_clipboard(ClipboardItem::new_string(text));
        });
    }

    /// Copies the current sentence to the system clipboard.
    fn copy_sentence(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.copy_text(self.inscription.text.clone(), window, cx);
        self.subtext = "The sentence has been carried to the ledger of the clipboard.".into();
        cx.notify();
    }

    /// Selects a style; selecting the active style again returns control
    /// to the Fates (no fixed style).
    fn toggle_style(&mut self, style: GenerationStyle, cx: &mut Context<Self>) {
        self.current_style = if self.current_style == Some(style) {
            None
        } else {
            Some(style)
        };
        self.save_preferences();
        cx.notify();
    }

    /// Adjusts one intensity dimension by `delta` (clamped by the engine).
    fn step_dimension(&mut self, dimension: FateDimension, delta: f32, cx: &mut Context<Self>) {
        let mut intensity = self.engine.intensity().clone();
        let current = intensity.level(dimension);
        intensity.set_level(dimension, current + delta);
        self.engine.set_intensity(intensity);
        self.save_preferences();
        cx.notify();
    }

    /// Replaces the whole profile with a preset.
    fn apply_preset(&mut self, preset: FateIntensity, cx: &mut Context<Self>) {
        self.engine.set_intensity(preset);
        self.save_preferences();
        cx.notify();
    }

    /// Nudges one of the generation dials by `delta`.
    pub(crate) fn step_generation_dial(
        &mut self,
        dial: GenerationDial,
        delta: f32,
        cx: &mut Context<Self>,
    ) {
        let mut settings = self.engine.settings().clone();
        let value = match dial {
            GenerationDial::Literary => &mut settings.literary_complexity,
            GenerationDial::Randomness => &mut settings.randomness,
            GenerationDial::Metaphor => &mut settings.metaphorical_intensity,
        };
        *value += delta;
        self.engine.set_settings(settings);
        self.save_preferences();
        cx.notify();
    }

    /// Cycles a discrete generation setting to its next step.
    pub(crate) fn cycle_generation_setting(
        &mut self,
        setting: DiscreteSetting,
        cx: &mut Context<Self>,
    ) {
        let mut settings = self.engine.settings().clone();
        match setting {
            DiscreteSetting::VocabularyComplexity => {
                settings.vocabulary_complexity = match settings.vocabulary_complexity {
                    crate::vocabulary::ComplexityLevel::Simple => {
                        crate::vocabulary::ComplexityLevel::Moderate
                    }
                    crate::vocabulary::ComplexityLevel::Moderate => {
                        crate::vocabulary::ComplexityLevel::Sophisticated
                    }
                    crate::vocabulary::ComplexityLevel::Sophisticated => {
                        crate::vocabulary::ComplexityLevel::Arcane
                    }
                    crate::vocabulary::ComplexityLevel::Arcane => {
                        crate::vocabulary::ComplexityLevel::Simple
                    }
                };
            }
            DiscreteSetting::SentenceLength => {
                settings.sentence_length = match settings.sentence_length {
                    SentenceLength::Short => SentenceLength::Medium,
                    SentenceLength::Medium => SentenceLength::Long,
                    SentenceLength::Long => SentenceLength::Short,
                };
            }
        }
        self.engine.set_settings(settings);
        self.save_preferences();
        cx.notify();
    }

    /// Restores the generation dials to their first principles.
    pub(crate) fn reset_generation_settings(&mut self, cx: &mut Context<Self>) {
        self.engine.set_settings(GenerationSettings::default());
        self.save_preferences();
        cx.notify();
    }

    /// Writes the standing wishes (intensity, style, dials) to the ledger.
    fn save_preferences(&self) {
        if let Some(store) = &self.ledger {
            let _ = store.save_setting(keys::INTENSITY, self.engine.intensity());
            let _ = store.save_setting(keys::STYLE, &self.current_style);
            let _ = store.save_setting(keys::GENERATION, self.engine.settings());
        }
    }

    /// Banishes a word from generation — or calls it back — and
    /// remembers the exile in the ledger.
    pub(crate) fn toggle_excluded(&mut self, word: &str, cx: &mut Context<Self>) {
        let word = word.trim().to_lowercase();
        if word.is_empty() {
            return;
        }
        if self.engine.is_excluded(&word) {
            self.engine.include_word(&word);
        } else {
            self.engine.exclude_word(&word);
        }
        if let Some(store) = &self.ledger {
            let _ = store.save_setting(keys::EXCLUDED, &self.engine.excluded_words());
        }
        cx.notify();
    }

    /// Holds (or releases) the sentence on stage.
    fn toggle_current_favorite(&mut self, cx: &mut Context<Self>) {
        if let (Some(store), Some(id)) = (&self.ledger, self.current_record)
            && let Ok(favorite) = store.toggle_favorite(id)
        {
            self.current_favorite = favorite;
            self.refresh_history();
            self.subtext = if favorite {
                "The sentence has been bound into the grimoire.".into()
            } else {
                "The sentence has been released.".into()
            };
            cx.notify();
        }
    }

    /// Holds (or releases) any recorded sentence by ledger id.
    pub(crate) fn toggle_favorite(&mut self, id: i64, cx: &mut Context<Self>) {
        if Some(id) == self.current_record {
            self.toggle_current_favorite(cx);
            return;
        }
        if let Some(store) = &self.ledger
            && store.toggle_favorite(id).is_ok()
        {
            self.refresh_history();
            cx.notify();
        }
    }

    /// Copies a recorded sentence (from the history panel).
    pub(crate) fn copy_record(
        &mut self,
        text: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.copy_text(text, window, cx);
        self.subtext = "The remembered sentence has been carried to the clipboard.".into();
        cx.notify();
    }

    /// Re-queries the recent history from the ledger.
    fn refresh_history(&mut self) {
        if let Some(store) = &self.ledger {
            self.history_cache = store.history(60).unwrap_or_default();
        }
    }

    /// Opens (or closes) one of the overlays.
    pub(crate) fn set_panel(&mut self, panel: Option<Panel>, cx: &mut Context<Self>) {
        self.active_panel = if self.active_panel == panel {
            None
        } else {
            panel
        };
        if self.active_panel == Some(Panel::History) {
            self.refresh_history();
        }
        cx.notify();
    }

    /// Forgets every recorded sentence.
    pub(crate) fn clear_history(&mut self, cx: &mut Context<Self>) {
        if let Some(store) = &self.ledger
            && let Ok(count) = store.clear_history()
        {
            self.current_record = None;
            self.current_favorite = false;
            self.refresh_history();
            self.subtext = format!("{count} sentences returned to the void.").into();
            cx.notify();
        }
    }

    /// Carries the ledger to disk as text or as a grimoire (Markdown).
    pub(crate) fn export_history(&mut self, markdown: bool, cx: &mut Context<Self>) {
        let Some(store) = &self.ledger else {
            self.subtext = "No ledger is open; there is nothing to export.".into();
            cx.notify();
            return;
        };
        let dir = Store::default_path().parent().map_or_else(
            || std::path::PathBuf::from("exports"),
            |parent| parent.join("exports"),
        );
        if std::fs::create_dir_all(&dir).is_err() {
            self.subtext = "The export shelf could not be built.".into();
            cx.notify();
            return;
        }
        let (kind, extension) = if markdown {
            ("grimoire", "md")
        } else {
            ("ledger", "txt")
        };
        let path = dir.join(export_filename(kind, extension));
        let result = store.history(100_000).and_then(|records| {
            let count = if markdown {
                export_markdown(&path, &records)
            } else {
                export_text(&path, &records)
            }?;
            Ok((count, path))
        });
        match result {
            Ok((count, path)) => {
                self.subtext = format!("{count} sentences carried to {}", path.display()).into();
            }
            Err(_) => {
                self.subtext = "The export was refused by the disk.".into();
            }
        }
        cx.notify();
    }

    /// Asks the dictionary-API oracle about the word of the day. The
    /// request runs off the UI thread — a background executor thread
    /// drives the tokio reactor — and whatever comes back (an answer,
    /// silence, or a closed gate) is reported in the lexicon.
    pub(crate) fn consult_oracle(&mut self, cx: &mut Context<Self>) {
        if self.oracle_busy {
            return;
        }
        let Some(client) = self.dictionary.clone() else {
            self.oracle_line =
                Some("No oracle was prepared; the hall remains its own master.".into());
            cx.notify();
            return;
        };
        let Some(word) = word_of_the_day(self.engine.semantics()).map(|entry| entry.word.clone())
        else {
            return;
        };

        self.oracle_busy = true;
        self.oracle_line = None;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let answer = cx
                .background_executor()
                .spawn(async move {
                    crate::vocabulary::dictionary_api::tokio_runtime().block_on(client.fetch(&word))
                })
                .await;
            let _ = this.update(cx, |this, cx| {
                this.oracle_busy = false;
                this.oracle_line = Some(match answer {
                    Ok(Some(cached)) => {
                        // What the oracle vouches for joins the engine's
                        // living lexicon, and the ledger remembers it, so
                        // future generations may use it in sessions to come.
                        let admitted = cached
                            .definitions
                            .first()
                            .map(|definition| {
                                format!("the oracle: {} — {}", cached.word, definition.definition)
                            })
                            .unwrap_or_else(|| "the oracle knows this word not.".to_string());
                        match dictionary_to_vocabulary(
                            &cached,
                            crate::vocabulary::SemanticCategory::Philosophy,
                        ) {
                            Some(entry) => {
                                let mut enriched: Vec<crate::vocabulary::VocabularyEntry> = this
                                    .ledger
                                    .as_ref()
                                    .and_then(|store| {
                                        store
                                            .load_setting(keys::ENRICHED)
                                            .ok()
                                            .flatten()
                                            .unwrap_or_default()
                                    })
                                    .unwrap_or_default();
                                enriched.retain(|old| old.word != entry.word);
                                enriched.push(entry.clone());
                                this.engine.enrich(entry);
                                if let Some(store) = &this.ledger {
                                    let _ = store.save_setting(keys::ENRICHED, &enriched);
                                }
                                format!("{admitted} — it joins the forge.").into()
                            }
                            None => admitted.into(),
                        }
                    }
                    Ok(None) => "the oracle knows this word not.".into(),
                    Err(_) => {
                        "the oracle is beyond reach — the hall stands alone (offline).".into()
                    }
                });
                cx.notify();
            });
        })
        .detach();
    }

    pub fn sentence(&self) -> &str {
        &self.inscription.text
    }
}

/// The floating generation dials, stepped by the settings panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GenerationDial {
    Literary,
    Randomness,
    Metaphor,
}

/// The discrete generation settings, cycled by the settings panel.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscreteSetting {
    VocabularyComplexity,
    SentenceLength,
}

impl Render for MainView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .size_full()
            .relative()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .bg(theme::background())
            .font_family("Georgia")
            .text_color(theme::primary_text())
            // -------------------------------------------------- atmosphere
            // A full-bleed veil (vignette, floor glow, sigil, embers)
            // painted beneath everything; absolute, so it takes no
            // layout space and the interface above is untouched.
            .child(atmosphere())
            // ------------------------------------------------- inscription
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .bg(theme::background_secondary())
                    .border_1()
                    .border_color(theme::gold_faint())
                    .px(px(64.0))
                    .py(px(44.0))
                    .max_w(px(720.0))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_3()
                            .child(ornament_rule())
                            .child(
                                div()
                                    .text_size(px(15.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme::antique_gold())
                                    .child("MASTER OF FATE"),
                            )
                            .child(ornament_rule()),
                    )
                    .child(
                        div()
                            .mt(px(24.0))
                            .mb(px(18.0))
                            .max_w(px(560.0))
                            .text_size(text_size_for(&self.inscription.text))
                            .line_height(relative(1.6))
                            .text_center()
                            .child(inscription_element(&self.inscription, self.generation)),
                    )
                    .child(
                        div()
                            .text_size(px(12.0))
                            .text_color(theme::secondary_text())
                            .child(self.subtext.clone()),
                    ),
            )
            // ---------------------------------------------------- controls
            .child(
                div()
                    .mt(px(20.0))
                    .w(px(660.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .child(match self.active_panel {
                        Some(Panel::History) => history_panel(self, cx).into_any_element(),
                        Some(Panel::Lexicon) => vocabulary_panel(self, cx).into_any_element(),
                        Some(Panel::Settings) => settings_panel(self, cx).into_any_element(),
                        None => self.dials_column(cx).into_any_element(),
                    }),
            )
    }
}

impl MainView {
    /// The generation and fate-intensity dials, as they stand when no
    /// overlay panel occupies the controls area.
    fn dials_column(&self, cx: &mut Context<Self>) -> Div {
        let generate = cx.listener(|this, _event, _window, cx| this.generate(cx));
        let copy = cx.listener(|this, _event, window, cx| this.copy_sentence(window, cx));
        let toggle = |style: GenerationStyle| {
            cx.listener(move |this, _event, _window, cx| this.toggle_style(style, cx))
        };

        // Weak handle so slider step callbacks (plain Fn, not listeners)
        // can reach the view state.
        let weak = cx.entity().downgrade();
        let slider_step = move |dimension: FateDimension| {
            let weak = weak.clone();
            Box::new(move |delta: f32, _window: &mut Window, cx: &mut App| {
                let _ = weak.update(cx, |this, cx| {
                    this.step_dimension(dimension, delta, cx);
                });
            }) as Box<dyn Fn(f32, &mut Window, &mut App) + 'static>
        };

        let intensity = self.engine.intensity().clone();

        div()
            .flex()
            .flex_col()
            .items_center()
            .gap_2()
            // sentence controls
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap_2()
                    .child(primary_button("generate", "Generate", generate))
                    .child(gothic_button("copy", "Copy", false, copy))
                    .child(gothic_button(
                        "favorite",
                        "†",
                        self.current_favorite,
                        cx.listener(|this, _event, _window, cx| this.toggle_current_favorite(cx)),
                    ))
                    .child(gothic_button(
                        "style-any",
                        "Let the Fates decide",
                        self.current_style.is_none(),
                        cx.listener(|this, _event, _window, cx| {
                            this.current_style = None;
                            this.save_preferences();
                            cx.notify();
                        }),
                    )),
            )
            // style selection
            .child(div().flex().flex_wrap().justify_center().gap_1().children(
                GenerationStyle::ALL.iter().map(|style| {
                    let style = *style;
                    gothic_button(
                        SharedString::from(format!("style-{:?}", style)),
                        style.name(),
                        self.current_style == Some(style),
                        toggle(style),
                    )
                }),
            ))
            .child(ornament_rule())
            // fate intensity: six dimensions, three per row
            .child(
                div().flex().gap_4().children(
                    FateDimension::ALL
                        .iter()
                        .take(3)
                        .map(|dimension| slider_for(&slider_step, &intensity, *dimension)),
                ),
            )
            .child(
                div().flex().gap_4().children(
                    FateDimension::ALL
                        .iter()
                        .skip(3)
                        .map(|dimension| slider_for(&slider_step, &intensity, *dimension)),
                ),
            )
            // profile presets
            .child(
                div().flex().flex_wrap().justify_center().gap_1().children(
                    [
                        ("Resolute Submission", FateIntensity::submission()),
                        ("Futile Defiance", FateIntensity::futile_defiance()),
                        ("Desolation", FateIntensity::desolation()),
                        ("The Struggle", FateIntensity::struggle()),
                        ("Clockwork", FateIntensity::clockwork()),
                    ]
                    .into_iter()
                    .map(|(label, preset)| {
                        let weak = cx.entity().downgrade();
                        let preset = preset.clone();
                        gothic_button(
                            SharedString::from(format!("preset-{}", label)),
                            label,
                            false,
                            move |_event, _window, cx: &mut App| {
                                let _ = weak.update(cx, |this, cx| {
                                    this.apply_preset(preset.clone(), cx);
                                });
                            },
                        )
                    }),
                ),
            )
            // ledger panels
            .child(
                div().flex().gap_1().children(
                    [
                        (Panel::History, "History"),
                        (Panel::Lexicon, "Lexicon"),
                        (Panel::Settings, "Settings"),
                    ]
                    .into_iter()
                    .map(|(panel, label)| {
                        gothic_button(
                            SharedString::from(format!("panel-{:?}", panel)),
                            label,
                            self.active_panel == Some(panel),
                            cx.listener(move |this, _event, _window, cx| {
                                this.set_panel(Some(panel), cx)
                            }),
                        )
                    }),
                ),
            )
            .child(
                div()
                    .text_size(px(10.0))
                    .text_color(theme::secondary_text())
                    .child("step the dials with − / + or the scroll wheel"),
            )
    }
}

/// Builds the step handler for one dimension of the intensity panel.
type StepFactory<'a> = &'a dyn Fn(FateDimension) -> StepHandler;

/// One intensity slider bound to a dimension.
fn slider_for(
    step: StepFactory<'_>,
    intensity: &FateIntensity,
    dimension: FateDimension,
) -> impl IntoElement {
    fate_slider(
        SharedString::from(format!("intensity-{}", dimension.name())),
        dimension.name(),
        intensity.level(dimension),
        step(dimension),
    )
}

fn ornament_rule() -> impl IntoElement {
    div().h(px(1.0)).w(px(64.0)).bg(theme::gold_faint())
}
