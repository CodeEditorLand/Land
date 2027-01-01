//! # Composite::Vocabulary::Predicate::Match::Suffix::ImplPredicate: Predicate for Suffix

impl Predicate for Suffix {

	fn Matches(&self, Value:&str) -> bool { Value.ends_with(&self.0) }
}

use super::MatchSuffix as Suffix;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
