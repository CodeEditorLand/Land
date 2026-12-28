//! # Composite::Vocabulary::Predicate::Contract::Predicate: Predicate

/// A predicate over one value.
pub trait Trait {

	/// Whether the value matches.
	fn Matches(&self, Value:&str) -> bool;
}
