//! # Composite::Vocabulary::Predicate::Match::Equals::ImplPredicate: Predicate for Equals

impl Predicate for Equals {

	fn Matches(&self, Value:&str) -> bool { Value == self.0 }
}

use super::MatchEquals as Equals;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
