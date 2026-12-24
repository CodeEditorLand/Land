//! # Composite::Vocabulary::Predicate::Compose::All: All

/// Every predicate must match.
pub struct Struct(pub Vec<Box<dyn Predicate>>);

pub mod ImplPredicate;

use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;
