//! The adjustable intensity profile across all six fate dimensions.

use serde::{Deserialize, Serialize};

use super::dimensions::FateDimension;

/// Intensities for every fate dimension, each clamped to `0.0..=1.0`.
///
/// The profile is the philosophical steering wheel of the generator: it is
/// consumed by [`super::weighting`] and, through it, by sentence composition.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FateIntensity {
    values: [f32; FateDimension::ALL.len()],
}

/// One clamped intensity value.
const MIN: f32 = 0.0;
const MAX: f32 = 1.0;

fn clamp(value: f32) -> f32 {
    value.clamp(MIN, MAX)
}

impl Default for FateIntensity {
    /// The default profile: resolute fatalism tempered by quiet defiance.
    fn default() -> Self {
        Self::submission()
    }
}

impl FateIntensity {
    /// A profile with every dimension at `0.5`.
    pub fn balanced() -> Self {
        Self {
            values: [0.5; FateDimension::ALL.len()],
        }
    }

    /// Absolute submission: high fatalism, no defiance.
    pub fn submission() -> Self {
        Self {
            values: [0.95, 0.05, 0.35, 0.45, 0.30, 0.85],
        }
    }

    /// Futile resistance: fatalism and defiance both burn.
    pub fn futile_defiance() -> Self {
        Self {
            values: [0.90, 0.90, 0.40, 0.70, 0.50, 0.60],
        }
    }

    /// Existential desolation: nihilism and despair dominate.
    pub fn desolation() -> Self {
        Self {
            values: [0.55, 0.15, 0.95, 0.95, 0.55, 0.35],
        }
    }

    /// The human struggle: existential responsibility raised against
    /// an indifferent universe.
    pub fn struggle() -> Self {
        Self {
            values: [0.45, 0.85, 0.35, 0.35, 0.95, 0.25],
        }
    }

    /// Immutable causality: determinism without sentiment.
    pub fn clockwork() -> Self {
        Self {
            values: [0.80, 0.10, 0.45, 0.30, 0.20, 0.95],
        }
    }

    pub fn level(&self, dimension: FateDimension) -> f32 {
        self.values[dimension as usize]
    }

    /// Sets a dimension's intensity; the value is clamped to `0.0..=1.0`.
    pub fn set_level(&mut self, dimension: FateDimension, level: f32) {
        self.values[dimension as usize] = clamp(level);
    }

    /// Returns a copy with one dimension adjusted; the value is clamped.
    pub fn with_level(mut self, dimension: FateDimension, level: f32) -> Self {
        self.set_level(dimension, level);
        self
    }

    /// The dominant dimensions, strongest first. Ties preserve dimension
    /// order, which keeps profile inspection stable.
    pub fn dominant(&self) -> Vec<(FateDimension, f32)> {
        let mut ranked: Vec<_> = FateDimension::ALL
            .into_iter()
            .map(|d| (d, self.level(d)))
            .collect();
        ranked.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        ranked
    }

    /// A short human-readable characterization, e.g. "resolute submission".
    pub fn characterization(&self) -> &'static str {
        let dominant = self.dominant()[0].0;
        let defiance = self.level(FateDimension::Defiance);
        let despair = self.level(FateDimension::Despair);
        match dominant {
            _ if defiance >= 0.7 && self.level(FateDimension::Fatalism) >= 0.7 => {
                "futile resistance"
            }
            FateDimension::Fatalism if defiance < 0.4 => "resolute submission",
            FateDimension::Defiance => "open rebellion",
            FateDimension::Nihilism if despair >= 0.7 => "existential desolation",
            FateDimension::Nihilism => "cold meaninglessness",
            FateDimension::Despair => "grieving darkness",
            FateDimension::Existentialism => "earnest self-examination",
            FateDimension::Determinism => "clockwork inevitability",
            _ => "uneasy balance",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_are_clamped() {
        let mut intensity = FateIntensity::balanced();
        intensity.set_level(FateDimension::Despair, 7.0);
        assert_eq!(intensity.level(FateDimension::Despair), 1.0);
        intensity.set_level(FateDimension::Despair, -3.0);
        assert_eq!(intensity.level(FateDimension::Despair), 0.0);
    }

    #[test]
    fn presets_have_their_signature_shapes() {
        let submission = FateIntensity::submission();
        assert!(
            submission.level(FateDimension::Fatalism) > submission.level(FateDimension::Defiance)
        );

        let futile = FateIntensity::futile_defiance();
        assert!(futile.level(FateDimension::Defiance) > 0.7);
        assert!(futile.level(FateDimension::Fatalism) > 0.7);

        let desolation = FateIntensity::desolation();
        assert!(desolation.level(FateDimension::Nihilism) > 0.8);
        assert!(desolation.level(FateDimension::Despair) > 0.8);
    }

    #[test]
    fn dominance_is_ranked_strongest_first() {
        let intensity = FateIntensity::struggle();
        let ranked = intensity.dominant();
        assert_eq!(ranked[0].0, FateDimension::Existentialism);
        assert!(ranked[0].1 >= ranked[1].1);
        assert_eq!(ranked.len(), FateDimension::ALL.len());
    }

    #[test]
    fn characterization_reflects_defiance_and_fatalism() {
        let futile = FateIntensity::futile_defiance();
        assert_eq!(futile.characterization(), "futile resistance");
        let submission = FateIntensity::submission();
        assert_eq!(submission.characterization(), "resolute submission");
    }
}
