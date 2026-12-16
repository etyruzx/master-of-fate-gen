//! The lexicon overlay: the vocabulary database laid bare, with a word
//! of the day and thematic filters.

use gpui::prelude::FluentBuilder;
use gpui::{
    Context, Div, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

use super::controls::{gothic_button, panel_header};
use super::main_view::MainView;
use super::theme;
use crate::generator::Semantics;
use crate::vocabulary::database::SelectionFilter;
use crate::vocabulary::{SemanticCategory, VocabularyEntry};

/// The lexicon panel, rendered in place of the dials.
pub fn vocabulary_panel(view: &MainView, cx: &mut Context<MainView>) -> Div {
    let close = cx.listener(|this, _event, _window, cx| this.set_panel(None, cx));
    let database = view.engine.semantics().database();

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(panel_header("THE LEXICON", close))
        .children(word_of_the_day(view.engine.semantics()).map(wotd_block))
        .child(gothic_button(
            SharedString::from("consult-oracle"),
            if view.oracle_busy {
                "The oracle is listening…"
            } else {
                "Consult the Oracle"
            },
            view.oracle_busy,
            cx.listener(|this, _event, _window, cx| this.consult_oracle(cx)),
        ))
        .children(view.oracle_line.clone().map(|line| {
            div()
                .text_size(px(11.0))
                .text_color(theme::primary_text())
                .text_center()
                .w_full()
                .px(px(14.0))
                .child(line)
        }))
        .child(
            div().flex().flex_wrap().justify_center().gap_1().children(
                std::iter::once((
                    SharedString::from("vocab-cat-all"),
                    "All".to_string(),
                    None::<SemanticCategory>,
                ))
                .chain(SemanticCategory::all().iter().map(|category| {
                    (
                        SharedString::from(format!("vocab-cat-{:?}", category)),
                        category.to_string(),
                        Some(*category),
                    )
                }))
                .map(|(id, label, category)| {
                    gothic_button(
                        id,
                        label,
                        view.vocab_category == category,
                        cx.listener(move |this, _event, _window, cx| {
                            this.vocab_category = category;
                            cx.notify();
                        }),
                    )
                }),
            ),
        )
        .child(
            div()
                .id("lexicon-list")
                .h(px(300.0))
                .w_full()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1()
                .children(
                    entries(view.engine.semantics(), view.vocab_category)
                        .into_iter()
                        .map(|entry| {
                            let excluded = view.engine.is_excluded(&entry.word);
                            let word = entry.word.clone();
                            lexicon_row(
                                entry,
                                excluded,
                                cx.listener(move |this, _event, _window, cx| {
                                    this.toggle_excluded(&word, cx)
                                }),
                            )
                        }),
                ),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(theme::secondary_text())
                .child(format!(
                    "{} words under the seal of the curated database · {} banished from the forge",
                    database.count(),
                    excluded_count(view),
                )),
        )
}

/// How many words are currently banished from generation.
fn excluded_count(view: &MainView) -> usize {
    view.engine.excluded_words().len()
}

/// The word of the day: one unusual word, chosen deterministically by
/// the calendar, that the database vouches for.
pub(crate) fn word_of_the_day(semantics: &Semantics) -> Option<&VocabularyEntry> {
    use chrono::Datelike;
    let words = semantics.database().all_words();
    if words.is_empty() {
        return None;
    }
    let ordinal = chrono::Local::now().ordinal() as usize;
    Some(words[ordinal % words.len()])
}

/// The word-of-the-day block: word, definition, and example usage.
fn wotd_block(word: &VocabularyEntry) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_1()
        .border_1()
        .border_color(theme::crimson())
        .px(px(14.0))
        .py(px(10.0))
        .w_full()
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(theme::secondary_text())
                        .child("WORD OF THE DAY"),
                )
                .child(
                    div()
                        .text_size(px(16.0))
                        .text_color(theme::antique_gold())
                        .child(word.word.clone()),
                )
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(theme::secondary_text())
                        .child(word.part_of_speech.to_string()),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(theme::primary_text())
                .text_center()
                .child(word.definition.clone()),
        )
        .children(word.example_usage.clone().map(|example| {
            div()
                .text_size(px(10.0))
                .text_color(theme::secondary_text())
                .text_center()
                .child(example)
        }))
}

/// The lexicon entries under the current category filter, borrowed —
/// the panel repaints every frame while the embers animate, so the
/// entries must not be cloned with it.
fn entries(semantics: &Semantics, category: Option<SemanticCategory>) -> Vec<&VocabularyEntry> {
    match category {
        Some(category) => semantics
            .database()
            .matching(SelectionFilter::new().in_category(category)),
        None => semantics.database().all_words(),
    }
}

/// One word of the database: its lemma, its grammar, its meaning, its
/// kin — and its standing before the forge, banished or admitted.
fn lexicon_row<F>(entry: &VocabularyEntry, excluded: bool, on_toggle: F) -> Div
where
    F: Fn(&gpui::ClickEvent, &mut gpui::Window, &mut gpui::App) + 'static,
{
    let kin = if entry.synonyms.is_empty() {
        String::new()
    } else {
        format!("kin: {}", entry.synonyms.join(", "))
    };
    let (word_color, definition_color, border_color) = if excluded {
        (
            theme::secondary_text(),
            theme::secondary_text(),
            theme::background_secondary(),
        )
    } else {
        (
            theme::antique_gold(),
            theme::primary_text(),
            theme::gold_faint(),
        )
    };

    div()
        .flex()
        .flex_col()
        .gap_1()
        .border_1()
        .border_color(border_color)
        .px(px(10.0))
        .py(px(6.0))
        .opacity(if excluded { 0.6 } else { 1.0 })
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(14.0))
                        .text_color(word_color)
                        .when(excluded, |word| word.line_through())
                        .child(entry.word.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .text_size(px(10.0))
                                .text_color(theme::secondary_text())
                                .child(format!(
                                    "{} · {:?} · {:?}",
                                    entry.part_of_speech, entry.complexity, entry.connotation
                                )),
                        )
                        .child(gothic_button(
                            SharedString::from(format!("lexicon-exclude-{}", entry.word)),
                            if excluded { "Restore" } else { "Exclude" },
                            false,
                            on_toggle,
                        )),
                ),
        )
        .child(
            div()
                .text_size(px(11.0))
                .text_color(definition_color)
                .child(entry.definition.clone()),
        )
        .children((!kin.is_empty()).then(|| {
            div()
                .text_size(px(10.0))
                .text_color(theme::gold_faint())
                .child(kin)
        }))
}
