//! # Composite::Vocabulary::Predicate::Match::Contains::ImplPredicate: Predicate for Contains

impl Predicate for Contains {

	fn Matches(&self, Value:&str) -> bool { Value.contains(&self.0) }
}

use super::MatchContains as Contains;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
