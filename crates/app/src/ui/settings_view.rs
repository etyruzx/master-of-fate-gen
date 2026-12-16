//! The settings overlay: the generation dials — vocabulary appetite,
//! sentence length, literary bias, randomness, and metaphor.

use gpui::{App, Context, Div, ParentElement, SharedString, Styled, Window, div, px};

use super::controls::{StepHandler, fate_slider, gothic_button, panel_header};
use super::main_view::{DiscreteSetting, GenerationDial, MainView};
use super::theme;

/// The settings panel, rendered in place of the fate dials.
pub fn settings_panel(view: &MainView, cx: &mut Context<MainView>) -> Div {
    let close = cx.listener(|this, _event, _window, cx| this.set_panel(None, cx));
    let settings = view.engine.settings().clone();

    // Weak handle so the dial steps (plain Fn) can reach the view.
    let weak = cx.entity().downgrade();
    let dial_step = move |dial: GenerationDial| {
        let weak = weak.clone();
        Box::new(move |delta: f32, _window: &mut Window, cx: &mut App| {
            let _ = weak.update(cx, |this, cx| this.step_generation_dial(dial, delta, cx));
        }) as StepHandler
    };

    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .child(panel_header("THE INSTRUMENT'S SETTINGS", close))
        .child(
            div().flex().gap_4().children(
                [
                    (
                        GenerationDial::Literary,
                        "Literary Complexity",
                        settings.literary_complexity,
                    ),
                    (
                        GenerationDial::Randomness,
                        "Randomness",
                        settings.randomness,
                    ),
                    (
                        GenerationDial::Metaphor,
                        "Metaphor Appetite",
                        settings.metaphorical_intensity,
                    ),
                ]
                .into_iter()
                .map(|(dial, label, value)| {
                    fate_slider(
                        SharedString::from(format!("dial-{:?}", dial)),
                        label,
                        value,
                        dial_step(dial),
                    )
                }),
            ),
        )
        .child(
            div()
                .flex()
                .gap_2()
                .child(gothic_button(
                    "setting-vocabulary",
                    format!("Vocabulary: {:?}", settings.vocabulary_complexity),
                    false,
                    cx.listener(|this, _event, _window, cx| {
                        this.cycle_generation_setting(DiscreteSetting::VocabularyComplexity, cx)
                    }),
                ))
                .child(gothic_button(
                    "setting-length",
                    format!("Sentence: {:?}", settings.sentence_length),
                    false,
                    cx.listener(|this, _event, _window, cx| {
                        this.cycle_generation_setting(DiscreteSetting::SentenceLength, cx)
                    }),
                )),
        )
        .child(gothic_button(
            "setting-reset",
            "Restore the first principles",
            false,
            cx.listener(|this, _event, _window, cx| this.reset_generation_settings(cx)),
        ))
        .child(
            div()
                .text_size(px(10.0))
                .text_color(theme::secondary_text())
                .child("every wish is remembered across the darkenings of the window"),
        )
}
