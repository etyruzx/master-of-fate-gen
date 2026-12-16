//! The atmosphere: everything that breathes behind the inscription.
//!
//! A layered veil rendered behind the interface — an inset vignette that
//! drinks the light at the edges, a burgundy glow rising from the floor,
//! a faint occult sigil, and drifting embers.
//!
//! Every element is built from verified GPUI primitives (absolute
//! positioning, repeating animations, box shadows, linear gradients);
//! the geometry is pure math so it can be tested without a window.

use std::f32::consts::{FRAC_PI_2, TAU};
use std::time::Duration;

use gpui::{
    Animation, AnimationExt, BoxShadow, Div, ElementId, Hsla, IntoElement, ParentElement,
    SharedString, Styled, div, linear_color_stop, linear_gradient, px, relative,
};

use super::theme;
use crate::generator::FateRng;

/// How many embers drift through the hall at once.
pub(crate) const EMBER_COUNT: usize = 22;

/// Marks set around the sigil's outer ring.
pub(crate) const SIGIL_MARKS: usize = 12;

/// The side of the sigil's square canvas, in logical pixels.
pub(crate) const SIGIL_SIZE: f32 = 360.0;

/// The full atmosphere layer: an absolutely positioned veil meant to be
/// the first child of a `relative` root, so the interface paints above it.
pub fn atmosphere() -> impl IntoElement {
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .child(vignette())
        .child(floor_glow())
        .child(sigil())
        .children(
            ember_specs()
                .iter()
                .enumerate()
                .map(|(index, spec)| ember_element(index, *spec)),
        )
}

// ---------------------------------------------------------------- embers

/// The choreography of one ember: where it starts, how it sways, how
/// fast it rises, and whether it burns gold or crimson.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct EmberSpec {
    /// Horizontal anchor as a fraction of the window width, `0..1`.
    pub x_base: f32,
    /// Horizontal sway amplitude as a fraction of the window width.
    pub sway: f32,
    /// Diameter in logical pixels.
    pub size: f32,
    /// Seconds for one full rise from floor to ceiling.
    pub duration_secs: f32,
    /// Offset into the cycle, `0..1`, so the embers are staggered.
    pub phase: f32,
    /// Gold embers are rarer; most burn crimson.
    pub gold: bool,
}

/// The deterministic ember cast. The same seed, the same embers, every
/// time the hall is entered — the room remembers its dead. Computed
/// once and parked in a `OnceLock`: the atmosphere repaints every
/// animation frame, so the cast must not be rebuilt with it.
pub(crate) fn ember_specs() -> &'static [EmberSpec] {
    static CAST: std::sync::OnceLock<Vec<EmberSpec>> = std::sync::OnceLock::new();
    CAST.get_or_init(|| {
        let mut rng = FateRng::with_seed(0x5EED_FA7E);
        (0..EMBER_COUNT)
            .map(|_| EmberSpec {
                x_base: rng.next_f32(),
                sway: 0.02 + rng.next_f32() * 0.06,
                size: 2.0 + rng.next_f32() * 3.5,
                duration_secs: 14.0 + rng.next_f32() * 18.0,
                phase: rng.next_f32(),
                gold: rng.next_f32() < 0.4,
            })
            .collect()
    })
}

/// Horizontal fraction, vertical fraction, and visibility of an ember at
/// wrapped cycle progress `t` in `0..1`. The ember rises from just below
/// the floor to just above the ceiling, sways on a sine, and fades in
/// over the first 15% of the climb and out over the last 30%.
pub(crate) fn ember_state(spec: &EmberSpec, t: f32) -> (f32, f32, f32) {
    let t = t.rem_euclid(1.0);
    let y = 1.06 - 1.12 * t;
    let x = spec.x_base + spec.sway * (TAU * t).sin();
    let fade_in = (t / 0.15).min(1.0);
    let fade_out = ((1.0 - t) / 0.30).min(1.0);
    let alpha = fade_in.min(fade_out).clamp(0.0, 1.0);
    (x, y, alpha)
}

/// One drifting ember: a glowing dot animated on a repeating cycle.
fn ember_element(index: usize, spec: EmberSpec) -> impl IntoElement {
    let color = if spec.gold {
        theme::antique_gold()
    } else {
        theme::crimson()
    };

    div()
        .absolute()
        .size(px(spec.size))
        .rounded_full()
        .bg(color.opacity(0.55))
        .shadow(vec![
            BoxShadow::new(px(0.), px(0.), color.opacity(0.5).into())
                .blur_radius(px(spec.size * 3.0)),
        ])
        .with_animation(
            ElementId::from(SharedString::from(format!("ember-{index}"))),
            Animation::new(Duration::from_secs_f32(spec.duration_secs)).repeat(),
            move |ember, progress| {
                let t = (progress + spec.phase) % 1.0;
                let (x, y, alpha) = ember_state(&spec, t);
                ember
                    .left(relative(x.clamp(-0.1, 1.1)))
                    .top(relative(y.clamp(-0.1, 1.1)))
                    .opacity(alpha)
            },
        )
}

// ---------------------------------------------------------------- sigil

/// The sigil: two concentric rings, crossing hairlines, twelve marks,
/// and a crimson heart — the geometry of the six fates, drawn faintly
/// enough to be felt rather than seen.
fn sigil() -> Div {
    let ring_gold = theme::gold_faint();

    div()
        .relative()
        .w(px(SIGIL_SIZE))
        .h(px(SIGIL_SIZE))
        .child(ring(SIGIL_SIZE - 24.0, ring_gold.opacity(0.35).into()))
        .child(ring(SIGIL_SIZE - 132.0, ring_gold.opacity(0.22).into()))
        .child(
            div()
                .absolute()
                .left(px(SIGIL_SIZE / 2.0 - 0.5))
                .top(px(0.))
                .w(px(1.0))
                .h(px(SIGIL_SIZE))
                .bg(ring_gold.opacity(0.15)),
        )
        .child(
            div()
                .absolute()
                .left(px(0.))
                .top(px(SIGIL_SIZE / 2.0 - 0.5))
                .w(px(SIGIL_SIZE))
                .h(px(1.0))
                .bg(ring_gold.opacity(0.15)),
        )
        .children((0..SIGIL_MARKS).map(|index| sigil_mark(index, SIGIL_MARKS)))
        .child(
            div()
                .absolute()
                .left(px(SIGIL_SIZE / 2.0 - 2.0))
                .top(px(SIGIL_SIZE / 2.0 - 2.0))
                .size(px(4.0))
                .rounded_full()
                .bg(theme::crimson().opacity(0.5)),
        )
}

/// A centered circular ring inscribed in the sigil's square.
fn ring(diameter: f32, color: Hsla) -> Div {
    let inset = (SIGIL_SIZE - diameter) / 2.0;
    div()
        .absolute()
        .left(px(inset))
        .top(px(inset))
        .size(px(diameter))
        .rounded_full()
        .border_1()
        .border_color(color)
}

/// The offset from the sigil's center of mark `index` of `count`,
/// starting at the twelve-o'clock position. Pure and testable.
pub(crate) fn sigil_mark_offset(index: usize, count: usize, radius: f32) -> (f32, f32) {
    let angle = TAU * index as f32 / count as f32 - FRAC_PI_2;
    (radius * angle.cos(), radius * angle.sin())
}

/// One of the twelve marks set around the outer ring.
fn sigil_mark(index: usize, count: usize) -> Div {
    let radius = (SIGIL_SIZE - 24.0) / 2.0;
    let (dx, dy) = sigil_mark_offset(index, count, radius);
    let center = SIGIL_SIZE / 2.0;
    div()
        .absolute()
        .left(px(center + dx - 1.5))
        .top(px(center + dy - 1.5))
        .size(px(3.0))
        .rounded_full()
        .bg(theme::antique_gold().opacity(0.45))
}

// ------------------------------------------------------- light and shade

/// Drinks the light at the window's edges: a heavy inset shadow of the
/// background color over the whole veil.
fn vignette() -> Div {
    div().absolute().inset_0().shadow(vec![
        BoxShadow::new(px(0.), px(0.), theme::background().opacity(0.6).into())
            .blur_radius(px(180.0))
            .spread_radius(px(48.0))
            .inset(),
    ])
}

/// A burgundy glow rising from the floor of the hall.
fn floor_glow() -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom_0()
        .h(px(200.0))
        .bg(linear_gradient(
            0.0,
            linear_color_stop(theme::burgundy().opacity(0.5), 0.0),
            linear_color_stop(theme::burgundy().opacity(0.0), 1.0),
        ))
}

// ----------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ember_specs_are_deterministic_and_in_range() {
        let first = ember_specs();
        let again = ember_specs();
        assert_eq!(first, again);
        assert_eq!(first.len(), EMBER_COUNT);

        let gold_count = first.iter().filter(|spec| spec.gold).count();
        assert!(gold_count > 0, "the cast should include gold embers");
        assert!(gold_count < EMBER_COUNT, "most embers should be crimson");

        for spec in first {
            assert!((0.0..1.0).contains(&spec.x_base));
            assert!((0.0..0.1).contains(&spec.sway));
            assert!((2.0..6.0).contains(&spec.size));
            assert!((14.0..32.0).contains(&spec.duration_secs));
            assert!((0.0..1.0).contains(&spec.phase));
        }
    }

    #[test]
    fn embers_rise_from_below_the_floor_to_above_the_ceiling() {
        let spec = EmberSpec {
            x_base: 0.5,
            sway: 0.0,
            size: 3.0,
            duration_secs: 20.0,
            phase: 0.0,
            gold: false,
        };

        let (_, start_y, start_alpha) = ember_state(&spec, 0.0);
        assert_eq!(start_y, 1.06);
        assert_eq!(start_alpha, 0.0, "embers are born unseen");

        let (mid_x, mid_y, mid_alpha) = ember_state(&spec, 0.5);
        assert!((mid_x - 0.5).abs() < 1e-6, "no sway means no drift");
        assert!((mid_y - 0.5).abs() < 1e-6, "halfway is mid-hall");
        assert_eq!(mid_alpha, 1.0);

        // The cycle wraps at t = 1.0 back to the birth state, so the end
        // of the climb is only approached — probe just before the seam.
        let (_, end_y, end_alpha) = ember_state(&spec, 0.999);
        assert!(end_y < 0.0, "the ember leaves above the ceiling");
        assert!(end_alpha < 0.05, "embers die unseen");
    }

    #[test]
    fn ember_cycle_wraps_without_a_visible_seam() {
        let spec = EmberSpec {
            x_base: 0.3,
            sway: 0.05,
            size: 3.0,
            duration_secs: 20.0,
            phase: 0.0,
            gold: true,
        };

        // At the seam both ends of the cycle are fully faded out, so the
        // jump in position is never seen.
        let (_, _, alpha_at_start) = ember_state(&spec, 0.0);
        let (_, _, alpha_at_end) = ember_state(&spec, 1.0);
        assert_eq!(alpha_at_start, 0.0);
        assert_eq!(alpha_at_end, 0.0);

        // Progress beyond one cycle wraps to the same state.
        let wrapped = ember_state(&spec, 1.25);
        let quarter = ember_state(&spec, 0.25);
        assert_eq!(wrapped, quarter);
    }

    #[test]
    fn sigil_marks_circumscribe_the_ring() {
        let radius = (SIGIL_SIZE - 24.0) / 2.0;

        // The first mark sits at twelve o'clock.
        let (x, y) = sigil_mark_offset(0, SIGIL_MARKS, radius);
        assert!(x.abs() < 1e-5);
        assert!((y + radius).abs() < 1e-5);

        // A quarter of the way around sits at three o'clock.
        let (x, y) = sigil_mark_offset(3, SIGIL_MARKS, radius);
        assert!((x - radius).abs() < 1e-5);
        assert!(y.abs() < 1e-5);

        // Every mark lies on the ring, and the set is evenly spaced.
        for index in 0..SIGIL_MARKS {
            let (x, y) = sigil_mark_offset(index, SIGIL_MARKS, radius);
            let distance = (x * x + y * y).sqrt();
            assert!((distance - radius).abs() < 1e-4);
        }
        let (first_x, _) = sigil_mark_offset(0, SIGIL_MARKS, radius);
        let (last_x, _) = sigil_mark_offset(SIGIL_MARKS - 1, SIGIL_MARKS, radius);
        assert!(first_x != last_x, "marks must not collapse together");
    }
}
