//! # Composite::Vocabulary::Predicate::Compose::All: All

/// Every predicate must match.
pub struct ComposeAll(pub Vec<Box<dyn Predicate>>);

pub mod ImplPredicate;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
