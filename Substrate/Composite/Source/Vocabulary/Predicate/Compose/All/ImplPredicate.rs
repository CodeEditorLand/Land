//! # Composite::Vocabulary::Predicate::Compose::All::ImplPredicate: Predicate for All

use super::Struct as All;
use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

impl Predicate for All {
	fn Matches(&self, Value:&str) -> bool {
		self.0.iter().all(|Each| Each.Matches(Value))
	}
}
