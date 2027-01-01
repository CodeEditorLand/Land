//! # Composite::Vocabulary::Predicate::Match::Prefix::ImplPredicate: Predicate for Prefix

impl Predicate for Prefix {

	fn Matches(&self, Value:&str) -> bool { Value.starts_with(&self.0) }
}

use super::MatchPrefix as Prefix;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
