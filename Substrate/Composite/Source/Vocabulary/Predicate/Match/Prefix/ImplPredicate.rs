//! # Composite::Vocabulary::Predicate::Match::Prefix::ImplPredicate: Predicate for Prefix

use super::Struct as Prefix;
use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

impl Predicate for Prefix {
	fn Matches(&self, Value:&str) -> bool { Value.starts_with(&self.0) }
}
