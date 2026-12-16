//! The central inscription: the generated sentence revealed
//! character-by-character, with philosophical terms set in gold.

use std::ops::Range;

use gpui::{
    Animation, AnimationExt, ElementId, FontStyle, FontWeight, HighlightStyle, Hsla, IntoElement,
    Pixels, SharedString, StyledText, px,
};

use crate::generator::{GrammaticalRole, Token};

use super::theme;

/// A sentence prepared for inscription rendering: its final text plus the
/// byte ranges of the emphasized (vocabulary) words.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inscription {
    pub text: String,
    /// `(byte range, emphasized)` for every token, in order.
    pub segments: Vec<(Range<usize>, bool)>,
}

impl Inscription {
    /// Builds the inscription from composed tokens, mirroring the
    /// engine's text normalization: single spaces between tokens, no
    /// space before punctuation, capitalized first letter, terminal
    /// period.
    pub fn from_tokens(tokens: &[Token]) -> Self {
        let mut text = String::new();
        let mut segments = Vec::with_capacity(tokens.len());

        for token in tokens {
            let is_punctuation = token.role == GrammaticalRole::Punctuation;
            if !text.is_empty() && !is_punctuation {
                text.push(' ');
            }
            let start = text.len();
            text.push_str(&token.text);
            segments.push((start..text.len(), token.emphasized && !is_punctuation));
        }

        if !text.ends_with(['.', '!', '?']) {
            text.push('.');
        }

        // Capitalize the first letter.
        {
            let mut chars = text.chars();
            if let Some(first) = chars.next() {
                let upper: String = first.to_uppercase().collect();
                text = upper + chars.as_str();
            }
        }

        Self { text, segments }
    }

    /// Total character count of the inscription text.
    pub fn char_count(&self) -> usize {
        self.text.chars().count()
    }
}

/// Text size adapted to the sentence length: longer sentences shrink to
/// keep the inscription contained.
pub fn text_size_for(text: &str) -> Pixels {
    let chars = text.chars().count();
    if chars < 90 {
        px(30.0)
    } else if chars < 150 {
        px(26.0)
    } else {
        px(22.0)
    }
}

/// The emphasized-word style: antique gold, semibold.
fn emphasized_style() -> HighlightStyle {
    HighlightStyle {
        color: Some(Hsla::from(theme::antique_gold())),
        font_weight: Some(FontWeight::SEMIBOLD),
        font_style: Some(FontStyle::Normal),
        ..Default::default()
    }
}

/// Builds the highlight list for a given reveal progress `0.0..=1.0`.
///
/// Characters fully revealed carry no highlight; a soft band of
/// characters at the reveal frontier fades in; characters beyond it are
/// fully faded out. Emphasized characters are additionally styled gold.
pub fn highlights_for(
    inscription: &Inscription,
    progress: f32,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let total = inscription.char_count().max(1);
    let band: f32 = 6.0;
    let frontier = progress.clamp(0.0, 1.0) * (total as f32 + band);

    let mut highlights = Vec::new();
    for (range, emphasized) in inscription.segments.iter() {
        // The character position of this token's start.
        let token_chars: usize = inscription.text[..range.start].chars().count();
        let token_len: usize = inscription.text[range.clone()].chars().count();

        for offset in 0..token_len.max(1) {
            let position = (token_chars + offset) as f32;
            let visibility = ((frontier - position) / band).clamp(0.0, 1.0);
            let mut style = if *emphasized {
                emphasized_style()
            } else {
                HighlightStyle::default()
            };
            if visibility < 1.0 {
                style.fade_out = Some(1.0 - visibility);
            }
            if style != HighlightStyle::default() || *emphasized {
                // Compute this character's byte range.
                let byte_start = inscription
                    .text
                    .char_indices()
                    .nth(token_chars + offset)
                    .map(|(byte, _)| byte)
                    .unwrap_or(range.end);
                let byte_end = inscription
                    .text
                    .char_indices()
                    .nth(token_chars + offset + 1)
                    .map(|(byte, _)| byte)
                    .unwrap_or(inscription.text.len());
                if byte_end > byte_start {
                    highlights.push((byte_start..byte_end, style));
                }
            }
        }
    }
    highlights
}

/// The inscription element: styled text with a reveal animation keyed to
/// the generation counter so each new sentence restarts the reveal.
pub fn inscription_element(inscription: &Inscription, generation: usize) -> impl IntoElement {
    let text: SharedString = inscription.text.clone().into();
    let data = inscription.clone();
    let id = ElementId::from(SharedString::from(format!("inscription-{generation}")));

    let styled = StyledText::new(text.clone()).with_highlights(highlights_for(inscription, 1.0));

    styled.with_animation(
        id,
        Animation::new(std::time::Duration::from_millis(
            (inscription.char_count() as u64 * 28).clamp(700, 3200),
        )),
        move |element, progress| element.with_highlights(highlights_for(&data, progress)),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fate::FateIntensity;
    use crate::generator::{GenerationEngine, GenerationStyle, GrammaticalRole, Token};

    #[test]
    fn from_tokens_matches_engine_text() {
        let mut engine = GenerationEngine::curated();
        engine.set_intensity(FateIntensity::desolation());
        for seed in 0..40u64 {
            let generated =
                engine.generate_seeded(Some(GenerationStyle::ALL[seed as usize % 7]), seed);
            let inscription = Inscription::from_tokens(generated.tokens());
            assert_eq!(inscription.text, generated.text(), "seed {seed}");
        }
    }

    #[test]
    fn segments_cover_the_whole_text() {
        let tokens = vec![
            Token::new("I", GrammaticalRole::Subject),
            Token::new("remain", GrammaticalRole::Verb),
            Token::emphasized("forsaken", GrammaticalRole::Modifier),
            Token::new(",", GrammaticalRole::Punctuation),
            Token::emphasized("witness", GrammaticalRole::Object),
        ];
        let inscription = Inscription::from_tokens(&tokens);
        assert_eq!(inscription.text, "I remain forsaken, witness.");
        // Every segment range must lie within the text and slice cleanly.
        for (range, _) in &inscription.segments {
            assert!(!inscription.text[range.clone()].is_empty());
        }
        assert_eq!(inscription.segments.len(), 5);
        assert!(inscription.segments[2].1, "forsaken must be emphasized");
        assert!(!inscription.segments[3].1, "comma must not be emphasized");
    }

    #[test]
    fn reveal_progress_hides_then_shows() {
        let tokens = vec![
            Token::new("I", GrammaticalRole::Subject),
            Token::new("remain", GrammaticalRole::Verb),
        ];
        let inscription = Inscription::from_tokens(&tokens);
        let hidden = highlights_for(&inscription, 0.0);
        assert!(!hidden.is_empty(), "nothing visible at progress 0");
        assert!(
            hidden.iter().all(|(_, style)| style.fade_out == Some(1.0)),
            "all characters hidden at progress 0"
        );
        let shown = highlights_for(&inscription, 1.0);
        assert!(
            shown.iter().all(|(_, style)| style.fade_out.is_none()),
            "no character faded at progress 1"
        );
    }
}
