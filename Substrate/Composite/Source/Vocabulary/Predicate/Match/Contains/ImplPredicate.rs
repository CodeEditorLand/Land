//! # Composite::Vocabulary::Predicate::Match::Contains::ImplPredicate: Predicate for Contains

use super::Struct as Contains;
use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

impl Predicate for Contains {
	fn Matches(&self, Value:&str) -> bool { Value.contains(&self.0) }
}
