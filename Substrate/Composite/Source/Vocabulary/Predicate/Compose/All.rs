//! # Composite::Vocabulary::Predicate::Compose::All: All

use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

/// Every predicate must match.
pub struct Struct(pub Vec<Box<dyn Predicate>>);

pub mod ImplPredicate;
