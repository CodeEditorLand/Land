//! # Composite::Vocabulary::Predicate::Compose::Any::ImplPredicate: Predicate for Any

impl Predicate for Any {

	fn Matches(&self, Value:&str) -> bool {
		self.0.iter().any(|Each| Each.Matches(Value))
	}
}

use super::ComposeAny as Any;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
