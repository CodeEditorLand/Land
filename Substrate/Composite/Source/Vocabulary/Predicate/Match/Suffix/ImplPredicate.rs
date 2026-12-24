//! # Composite::Vocabulary::Predicate::Match::Suffix::ImplPredicate: Predicate for Suffix

use super::Struct as Suffix;
use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

impl Predicate for Suffix {
	fn Matches(&self, Value:&str) -> bool { Value.ends_with(&self.0) }
}
