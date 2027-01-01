//! # Eliminate::Transform::Analyze::Safe::Measure::NodeCounter: the visitor that counts every expression node

/// The visitor that counts every expression node.
pub(in crate::Transform::Analyze::Safe) struct MeasureNodeCounter {
	pub(in crate::Transform::Analyze::Safe) Count: usize,
}

#[path = "NodeCounter/Visit.rs"]
mod Visit;
