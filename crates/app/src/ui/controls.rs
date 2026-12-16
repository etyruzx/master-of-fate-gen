//! Reusable gothic controls: buttons and style pills.

use std::rc::Rc;

use gpui::{
    App, ClickEvent, Div, ElementId, InteractiveElement, IntoElement, ParentElement, ScrollDelta,
    ScrollEvent, SharedString, Stateful, StatefulInteractiveElement, Styled, Window, div, px,
    relative,
};

use super::theme;

/// A restrained, bordered button in the gothic idiom.
///
/// Buttons are built as elements rather than view components so they can
/// be spliced directly into any parent layout.
pub fn gothic_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    selected: bool,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    let (border, text) = if selected {
        (theme::crimson(), theme::antique_gold())
    } else {
        (theme::gold_faint(), theme::secondary_text())
    };

    div()
        .id(id.into())
        .px(px(14.0))
        .py(px(6.0))
        .border_1()
        .border_color(border)
        .text_size(px(12.0))
        .text_color(text)
        .cursor_pointer()
        .hover(move |style| style.border_color(theme::antique_gold()))
        .on_click(on_click)
        .child(label.into())
}

/// The primary action button, carrying the crimson accent.
pub fn primary_button(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    gothic_button(id, label, true, on_click)
}

/// A step callback for a slider: receives the signed delta in `0..=1`
/// units to apply to the dimension's intensity.
pub type StepHandler = Box<dyn Fn(f32, &mut Window, &mut App) + 'static>;

/// The header every overlay panel wears: a small-caps title and the way
/// back to the dials.
pub fn panel_header(
    title: &'static str,
    on_close: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    div()
        .flex()
        .items_center()
        .gap_3()
        .child(div().h(px(1.0)).w(px(48.0)).bg(theme::gold_faint()))
        .child(
            div()
                .text_size(px(13.0))
                .text_color(theme::antique_gold())
                .child(title),
        )
        .child(div().h(px(1.0)).w(px(48.0)).bg(theme::gold_faint()))
        .child(gothic_button(
            "panel-close",
            "Return to the dials",
            false,
            on_close,
        ))
}

/// A single fate-intensity control: a labeled track with a crimson fill,
/// adjusted by the scroll wheel over the track or the flanking
/// step buttons. Kept visually quiet — it serves the inscription.
pub fn fate_slider(
    id: impl Into<ElementId>,
    label: impl Into<SharedString>,
    value: f32,
    on_step: StepHandler,
) -> impl IntoElement {
    let id = id.into();
    let value = value.clamp(0.0, 1.0);
    let label: SharedString = label.into();
    let percent = format!("{}%", (value * 100.0).round() as i32);
    let track_id = ElementId::from(SharedString::from(format!("{}-track", id)));
    let minus_id = ElementId::from(SharedString::from(format!("{}-minus", id)));
    let plus_id = ElementId::from(SharedString::from(format!("{}-plus", id)));

    // The handler is shared by three controls, so it is parked in an Rc.
    let on_step = Rc::new(on_step);

    let scroll_step = {
        let on_step = on_step.clone();
        move |event: &ScrollEvent, window: &mut Window, cx: &mut App| {
            let lines = match event.delta {
                ScrollDelta::Lines(delta) => -delta.y,
                ScrollDelta::Pixels(delta) => (-delta.y / 24.0).into(),
            };
            window.prevent_default();
            (on_step)(lines * 0.05, window, cx);
        }
    };

    let minus_step = {
        let on_step = on_step.clone();
        move |window: &mut Window, cx: &mut App| (on_step)(-0.05, window, cx)
    };
    let plus_step = {
        let on_step = on_step.clone();
        move |window: &mut Window, cx: &mut App| (on_step)(0.05, window, cx)
    };

    div()
        .id(id)
        .flex()
        .flex_col()
        .gap_1()
        // label row
        .child(
            div()
                .flex()
                .justify_between()
                .text_size(px(11.0))
                .text_color(theme::secondary_text())
                .child(label)
                .child(
                    div()
                        .text_color(theme::antique_gold())
                        .child(SharedString::from(percent)),
                ),
        )
        // track row: minus, fill track, plus
        .child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(step_button(minus_id, "−", move |window, cx| {
                    (minus_step)(window, cx)
                }))
                .child(
                    div()
                        .id(track_id)
                        .flex_1()
                        .h(px(4.0))
                        .bg(theme::gold_faint())
                        .overflow_hidden()
                        .on_scroll(scroll_step)
                        .child(div().h_full().w(relative(value)).bg(theme::crimson())),
                )
                .child(step_button(plus_id, "+", move |window, cx| {
                    (plus_step)(window, cx)
                })),
        )
}

/// A minimal square step button for the slider ends.
fn step_button(
    id: ElementId,
    glyph: &'static str,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> Stateful<Div> {
    div()
        .id(id)
        .w(px(16.0))
        .h(px(16.0))
        .flex()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(theme::gold_faint())
        .text_size(px(11.0))
        .text_color(theme::secondary_text())
        .cursor_pointer()
        .hover(move |style| style.border_color(theme::antique_gold()))
        .on_click(move |_event, window, cx| on_click(window, cx))
        .child(glyph)
}
