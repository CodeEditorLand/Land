//! # Eliminate::Transform::Analyze::Safe::Check::FreeNames: the free path names of an expression

/// The visitor that collects the free path names of an expression.
pub(in crate::Transform::Analyze::Safe) struct Struct<'a> {

	/// The names seen so far.
	pub(in crate::Transform::Analyze::Safe) Names:&'a mut Vec<String>,
}

#[path = "FreeNames/Visit.rs"]
mod Visit;
