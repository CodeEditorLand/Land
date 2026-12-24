//! # Composite::Vocabulary::Predicate::Compose::Any: Any

use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

/// At least one predicate must match.
pub struct Struct(pub Vec<Box<dyn Predicate>>);

pub mod ImplPredicate;
