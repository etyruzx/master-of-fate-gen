//! The six philosophical dimensions along which fate may be measured.

use serde::{Deserialize, Serialize};
use std::fmt;

/// A single axis of the philosophical profile of generated sentences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum FateDimension {
    /// Degree of inevitability and submission.
    Fatalism,
    /// Resistance against destiny.
    Defiance,
    /// Degree of existential meaninglessness.
    Nihilism,
    /// Emotional darkness and hopelessness.
    Despair,
    /// Focus on human existence and responsibility.
    Existentialism,
    /// Degree of predetermined causality.
    Determinism,
}

impl FateDimension {
    /// Every dimension, in a stable order used for storage and iteration.
    pub const ALL: [FateDimension; 6] = [
        FateDimension::Fatalism,
        FateDimension::Defiance,
        FateDimension::Nihilism,
        FateDimension::Despair,
        FateDimension::Existentialism,
        FateDimension::Determinism,
    ];

    pub fn name(self) -> &'static str {
        match self {
            FateDimension::Fatalism => "Fatalism",
            FateDimension::Defiance => "Defiance",
            FateDimension::Nihilism => "Nihilism",
            FateDimension::Despair => "Despair",
            FateDimension::Existentialism => "Existentialism",
            FateDimension::Determinism => "Determinism",
        }
    }

    pub fn description(self) -> &'static str {
        match self {
            FateDimension::Fatalism => "The degree to which destiny is accepted as inevitable",
            FateDimension::Defiance => "The spirit of resistance raised against destiny",
            FateDimension::Nihilism => "The weight given to meaninglessness",
            FateDimension::Despair => "The emotional darkness of the utterance",
            FateDimension::Existentialism => {
                "The attention paid to human existence and responsibility"
            }
            FateDimension::Determinism => "The sense of a universe governed by immutable causality",
        }
    }
}

impl fmt::Display for FateDimension {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dimension_has_a_distinct_name() {
        let names: Vec<_> = FateDimension::ALL.iter().map(|d| d.name()).collect();
        let unique: std::collections::HashSet<_> = names.iter().collect();
        assert_eq!(names.len(), 6);
        assert_eq!(unique.len(), 6);
    }
}
