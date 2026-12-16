//! Translation of a [`FateIntensity`] profile into concrete selection
//! weights over semantic categories and connotations.
//!
//! This module is the bridge between the philosophical profile and the
//! generator: it decides *which corners of the lexicon* a sentence draws
//! from, and with what emotional color. It is pure and deterministic.

use std::collections::HashMap;

use crate::vocabulary::{Connotation, SemanticCategory};

use super::dimensions::FateDimension;
use super::intensity::FateIntensity;

/// Weights derived from an intensity profile.
#[derive(Debug, Clone)]
pub struct SemanticWeights {
    /// Relative weight per thematic category (all entries > 0).
    category_weights: HashMap<SemanticCategory, f32>,
    /// Relative affinity per connotation (all entries > 0).
    connotation_weights: Vec<(Connotation, f32)>,
}

/// Baseline weight every category and connotation starts from, so that no
/// corner of the lexicon is ever fully unreachable.
const BASE: f32 = 1.0;

/// How strongly one full-intensity dimension can push a weight above base.
const PUSH: f32 = 2.0;

/// How strongly a full-intensity dimension can pull a weight below base.
const PULL: f32 = 0.6;

impl SemanticWeights {
    /// Derives selection weights from an intensity profile.
    pub fn derive(intensity: &FateIntensity) -> Self {
        let mut categories: HashMap<SemanticCategory, f32> =
            SemanticCategory::thematic_categories()
                .iter()
                .map(|c| (*c, BASE))
                .collect();
        let mut connotations: Vec<(Connotation, f32)> = [
            Connotation::Positive,
            Connotation::Negative,
            Connotation::Neutral,
            Connotation::Melancholic,
            Connotation::Ominous,
            Connotation::Sublime,
        ]
        .into_iter()
        .map(|c| (c, BASE))
        .collect();

        // Each dimension is expressed as (category, delta) pushes. Positive
        // deltas amplify a category; negative ones starve it.
        let category_pushes: [(FateDimension, &[(SemanticCategory, f32)]); 6] = [
            (
                FateDimension::Fatalism,
                &[
                    (SemanticCategory::Fate, PUSH),
                    (SemanticCategory::Time, PUSH * 0.6),
                    (SemanticCategory::Authority, PUSH * 0.5),
                    (SemanticCategory::Resistance, -PULL),
                ],
            ),
            (
                FateDimension::Defiance,
                &[
                    (SemanticCategory::Resistance, PUSH),
                    (SemanticCategory::Authority, PUSH * 0.4),
                    (SemanticCategory::Helplessness, -PULL),
                ],
            ),
            (
                FateDimension::Nihilism,
                &[
                    (SemanticCategory::Philosophy, PUSH),
                    (SemanticCategory::Existence, PUSH * 0.7),
                    (SemanticCategory::Resistance, -PULL * 0.5),
                ],
            ),
            (
                FateDimension::Despair,
                &[
                    (SemanticCategory::Emotion, PUSH),
                    (SemanticCategory::Gothic, PUSH * 0.9),
                    (SemanticCategory::Resistance, -PULL * 0.5),
                ],
            ),
            (
                FateDimension::Existentialism,
                &[
                    (SemanticCategory::Existence, PUSH),
                    (SemanticCategory::Philosophy, PUSH * 0.6),
                ],
            ),
            (
                FateDimension::Determinism,
                &[
                    (SemanticCategory::Fate, PUSH * 0.7),
                    (SemanticCategory::Time, PUSH),
                    (SemanticCategory::Cosmic, PUSH * 0.6),
                ],
            ),
        ];

        for (dimension, pushes) in category_pushes {
            let level = intensity.level(dimension);
            for (category, delta) in pushes {
                let weight = categories.entry(*category).or_insert(BASE);
                *weight += delta * level;
            }
        }

        // Connotation pushes: the emotional color each dimension favors.
        let connotation_pushes: [(FateDimension, &[(Connotation, f32)]); 6] = [
            (
                FateDimension::Fatalism,
                &[
                    (Connotation::Ominous, PUSH * 0.8),
                    (Connotation::Sublime, PUSH * 0.3),
                ],
            ),
            (
                FateDimension::Defiance,
                &[(Connotation::Negative, PUSH * 0.5)],
            ),
            (
                FateDimension::Nihilism,
                &[
                    (Connotation::Neutral, PUSH * 0.7),
                    (Connotation::Sublime, -PULL),
                ],
            ),
            (
                FateDimension::Despair,
                &[
                    (Connotation::Melancholic, PUSH),
                    (Connotation::Ominous, PUSH * 0.6),
                    (Connotation::Positive, -PULL),
                ],
            ),
            (
                FateDimension::Existentialism,
                &[
                    (Connotation::Sublime, PUSH * 0.7),
                    (Connotation::Neutral, PUSH * 0.4),
                ],
            ),
            (
                FateDimension::Determinism,
                &[
                    (Connotation::Neutral, PUSH * 0.5),
                    (Connotation::Ominous, PUSH * 0.4),
                ],
            ),
        ];

        for (dimension, pushes) in connotation_pushes {
            let level = intensity.level(dimension);
            for (connotation, delta) in pushes {
                if let Some(weight) = connotations
                    .iter_mut()
                    .find(|(candidate, _)| candidate == connotation)
                {
                    weight.1 += delta * level;
                }
            }
        }

        // Weights must remain strictly positive after all pushes.
        for weight in categories.values_mut() {
            *weight = weight.max(0.05);
        }
        for (_, weight) in connotations.iter_mut() {
            *weight = weight.max(0.05);
        }

        Self {
            category_weights: categories,
            connotation_weights: connotations,
        }
    }

    pub fn category_weight(&self, category: SemanticCategory) -> f32 {
        self.category_weights
            .get(&category)
            .copied()
            .unwrap_or(BASE)
    }

    pub fn connotation_weight(&self, connotation: Connotation) -> f32 {
        self.connotation_weights
            .iter()
            .find(|(candidate, _)| *candidate == connotation)
            .map(|(_, weight)| *weight)
            .unwrap_or(BASE)
    }

    /// All thematic categories paired with their weights, ordered by the
    /// canonical category list so iteration is stable.
    pub fn weighted_categories(&self) -> Vec<(SemanticCategory, f32)> {
        SemanticCategory::thematic_categories()
            .iter()
            .map(|category| (*category, self.category_weight(*category)))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn despair_pulls_toward_emotion_and_away_from_resistance() {
        let mut intensity = FateIntensity::balanced();
        intensity.set_level(FateDimension::Despair, 1.0);
        let weights = SemanticWeights::derive(&intensity);
        assert!(
            weights.category_weight(SemanticCategory::Emotion)
                > weights.category_weight(SemanticCategory::Resistance)
        );
    }

    #[test]
    fn defiance_pushes_resistance_above_helplessness() {
        let mut intensity = FateIntensity::balanced();
        intensity.set_level(FateDimension::Defiance, 1.0);
        let weights = SemanticWeights::derive(&intensity);
        assert!(
            weights.category_weight(SemanticCategory::Resistance)
                > weights.category_weight(SemanticCategory::Helplessness)
        );
    }

    #[test]
    fn all_weights_remain_positive_in_every_preset() {
        for intensity in [
            FateIntensity::submission(),
            FateIntensity::futile_defiance(),
            FateIntensity::desolation(),
            FateIntensity::struggle(),
            FateIntensity::clockwork(),
        ] {
            let weights = SemanticWeights::derive(&intensity);
            for (category, weight) in weights.weighted_categories() {
                assert!(weight > 0.0, "non-positive weight for {category}");
            }
            for connotation in [
                Connotation::Positive,
                Connotation::Negative,
                Connotation::Neutral,
                Connotation::Melancholic,
                Connotation::Ominous,
                Connotation::Sublime,
            ] {
                assert!(
                    weights.connotation_weight(connotation) > 0.0,
                    "non-positive weight for {connotation:?}"
                );
            }
        }
    }

    #[test]
    fn balanced_profile_keeps_weights_near_baseline() {
        let weights = SemanticWeights::derive(&FateIntensity::balanced());
        for (category, weight) in weights.weighted_categories() {
            assert!(
                (BASE - 0.5..=BASE + 2.0).contains(&weight),
                "{category} weight {weight} drifted far from baseline"
            );
        }
    }
}
