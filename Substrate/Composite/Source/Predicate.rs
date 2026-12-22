//! # Composite::Predicate: pure predicates over string values
//!
//! ## Contract
//!
//! - `Predicate` is the trait; `Equals`, `Contains`, `Starts_With`,
//!   `Ends_With`, `Matches` and the combinators are pure.
//!
//! ## Limits
//!
//! - No I/O; matching is the fixed implementation.

/// A predicate over one value.
pub trait Predicate {

	/// Whether the value matches.
	fn Matches(&self, Value:&str) -> bool;
}

/// Exact equality.
pub struct Equals(pub String);

impl Predicate for Equals {

	fn Matches(&self, Value:&str) -> bool { Value == self.0 }
}

/// Substring containment.
pub struct Contains(pub String);

impl Predicate for Contains {

	fn Matches(&self, Value:&str) -> bool { Value.contains(&self.0) }
}

/// Prefix match.
pub struct Prefix(pub String);

impl Predicate for Prefix {

	fn Matches(&self, Value:&str) -> bool { Value.starts_with(&self.0) }
}

/// Suffix match.
pub struct Suffix(pub String);

impl Predicate for Suffix {

	fn Matches(&self, Value:&str) -> bool { Value.ends_with(&self.0) }
}

/// Every predicate must match.
pub struct All(pub Vec<Box<dyn Predicate>>);

impl Predicate for All {

	fn Matches(&self, Value:&str) -> bool {
		self.0.iter().all(|Each| Each.Matches(Value))
	}
}

/// At least one predicate must match.
pub struct Any(pub Vec<Box<dyn Predicate>>);

impl Predicate for Any {

	fn Matches(&self, Value:&str) -> bool {
		self.0.iter().any(|Each| Each.Matches(Value))
	}
}

/// Negate a predicate.
pub struct Not(pub Box<dyn Predicate>);

impl Predicate for Not {

	fn Matches(&self, Value:&str) -> bool { !self.0.Matches(Value) }
}
