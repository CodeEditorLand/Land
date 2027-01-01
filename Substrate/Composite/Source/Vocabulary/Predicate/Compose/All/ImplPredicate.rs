//! # Composite::Vocabulary::Predicate::Compose::All::ImplPredicate: Predicate for All

impl Predicate for All {

	fn Matches(&self, Value:&str) -> bool {
		self.0.iter().all(|Each| Each.Matches(Value))
	}
}

use super::ComposeAll as All;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
