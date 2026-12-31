//! # Composite::Vocabulary::Predicate::Compose::Any: Any

/// At least one predicate must match.
pub struct ComposeAny(pub Vec<Box<dyn Predicate>>);

pub mod ImplPredicate;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
