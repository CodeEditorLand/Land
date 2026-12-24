//! # Eliminate::Transform::Analyze::Safe::Measure: the size, effect and unsafe walks

#[path = "Measure/ContainsUnsafe.rs"]
pub(in crate::Transform::Analyze::Safe) mod ContainsUnsafe;

#[path = "Measure/EffectDetector.rs"]
pub(in crate::Transform::Analyze::Safe) mod EffectDetector;

#[path = "Measure/NodeCount.rs"]
pub(in crate::Transform::Analyze::Safe) mod NodeCount;

#[path = "Measure/NodeCounter.rs"]
pub(in crate::Transform::Analyze::Safe) mod NodeCounter;

#[path = "Measure/UnsafeDetector.rs"]
pub(in crate::Transform::Analyze::Safe) mod UnsafeDetector;
