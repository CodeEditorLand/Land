//! # Eliminate::Transform::Analyze::Safe::Measure::UnsafeDetector: the visitor that notices an unsafe block

/// The visitor that notices an `unsafe` block.
pub(in crate::Transform::Analyze::Safe) struct Struct {

	pub(in crate::Transform::Analyze::Safe) Found:bool,
}

#[path = "UnsafeDetector/Visit.rs"]
mod Visit;
