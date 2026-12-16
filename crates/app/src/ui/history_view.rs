//! The history overlay: the chronicle of utterances, with favorites,
//! copying, exports, and oblivion.

use gpui::{
    Context, Div, InteractiveElement, ParentElement, SharedString, StatefulInteractiveElement,
    Styled, div, px,
};

use super::controls::{gothic_button, panel_header};
use super::main_view::MainView;
use super::theme;
use crate::storage::SentenceRecord;

/// How many utterances the chronicle displays.
const SHOWN: usize = 60;

/// The history panel, rendered in place of the dials.
pub fn history_panel(view: &MainView, cx: &mut Context<MainView>) -> Div {
    let close = cx.listener(|this, _event, _window, cx| this.set_panel(None, cx));

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(panel_header("THE CHRONICLE", close))
        .child(
            div()
                .id("history-list")
                .h(px(360.0))
                .w_full()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .gap_1()
                .children(
                    view.history_cache
                        .iter()
                        .take(SHOWN)
                        .map(|record| history_row(record, cx)),
                ),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(gothic_button(
                    "export-txt",
                    "Export as Text",
                    false,
                    cx.listener(|this, _event, _window, cx| this.export_history(false, cx)),
                ))
                .child(gothic_button(
                    "export-md",
                    "Export as Grimoire",
                    false,
                    cx.listener(|this, _event, _window, cx| this.export_history(true, cx)),
                ))
                .child(gothic_button(
                    "clear-history",
                    "Forget All",
                    false,
                    cx.listener(|this, _event, _window, cx| this.clear_history(cx)),
                )),
        )
        .child(
            div()
                .text_size(px(10.0))
                .text_color(theme::secondary_text())
                .child(if view.history_cache.is_empty() {
                    "the ledger is empty — nothing has been uttered"
                } else {
                    "† marks the sentences held dear; exports rest beside the ledger"
                }),
        )
}

/// One remembered utterance: the sentence, its provenance, and the
/// small rituals (hold, copy) performed upon it.
fn history_row(record: &SentenceRecord, cx: &mut Context<MainView>) -> Div {
    let id = record.id;
    let text = record.text.clone();
    let when = record
        .created_at
        .get(..16)
        .unwrap_or(&record.created_at)
        .replace('T', " · ");

    div()
        .flex()
        .flex_col()
        .gap_1()
        .border_1()
        .border_color(theme::gold_faint())
        .px(px(10.0))
        .py(px(6.0))
        .child(
            div()
                .text_size(px(12.0))
                .text_color(if record.favorite {
                    theme::antique_gold()
                } else {
                    theme::primary_text()
                })
                .child(record.text.clone()),
        )
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(10.0))
                        .text_color(theme::secondary_text())
                        .child(format!("{} · {} · {}", record.style, record.template, when)),
                )
                .child(
                    div()
                        .flex()
                        .gap_1()
                        .child(gothic_button(
                            SharedString::from(format!("history-favorite-{id}")),
                            "†",
                            record.favorite,
                            cx.listener(move |this, _event, _window, cx| {
                                this.toggle_favorite(id, cx)
                            }),
                        ))
                        .child(gothic_button(
                            SharedString::from(format!("history-copy-{id}")),
                            "Copy",
                            false,
                            cx.listener(move |this, _event, window, cx| {
                                this.copy_record(text.clone(), window, cx)
                            }),
                        )),
                ),
        )
}
