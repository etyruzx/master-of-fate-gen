//! The Fate Intensity Engine: philosophical dimensions, intensity
//! profiles, and the weighting that steers vocabulary selection.

pub mod dimensions;
pub mod intensity;
pub mod weighting;

pub use dimensions::FateDimension;
pub use intensity::FateIntensity;
pub use weighting::SemanticWeights;
