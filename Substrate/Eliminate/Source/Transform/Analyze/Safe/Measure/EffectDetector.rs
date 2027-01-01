//! # Eliminate::Transform::Analyze::Safe::Measure::EffectDetector: the visitor that refuses acting expressions

/// The visitor that refuses every expression form that can act, borrow a
/// temporary or fail.
pub(in crate::Transform::Analyze::Safe) struct MeasureEffectDetector {

	pub(in crate::Transform::Analyze::Safe) Pure:bool,
}

#[path = "EffectDetector/Visit.rs"]
mod Visit;
