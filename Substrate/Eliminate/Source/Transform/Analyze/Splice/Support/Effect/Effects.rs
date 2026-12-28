//! # Eliminate::Transform::Analyze::Splice::Support::Effect::Effects: the visitor that notices any effectful expression

/// The visitor that notices any effectful expression.
pub(in super::super::super) struct Struct {

	/// True once an effectful expression is seen.
	pub(in super::super::super) Found:bool,
}

mod Visit;
