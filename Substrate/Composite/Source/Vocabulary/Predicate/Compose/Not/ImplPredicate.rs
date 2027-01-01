//! # Composite::Vocabulary::Predicate::Compose::Not::ImplPredicate: Predicate for Not

impl Predicate for Not {

	fn Matches(&self, Value:&str) -> bool { !self.0.Matches(Value) }
}

use super::ComposeNot as Not;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
