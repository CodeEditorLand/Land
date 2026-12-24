//! # Composite::Vocabulary::Predicate::Compose::Not::ImplPredicate: Predicate for Not

use super::Struct as Not;
use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

impl Predicate for Not {
	fn Matches(&self, Value:&str) -> bool { !self.0.Matches(Value) }
}
