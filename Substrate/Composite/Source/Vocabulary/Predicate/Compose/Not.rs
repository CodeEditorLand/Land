//! # Composite::Vocabulary::Predicate::Compose::Not: Not

/// Negate a predicate.
pub struct ComposeNot(pub Box<dyn Predicate>);

pub mod ImplPredicate;

use crate::Vocabulary::Predicate::Contract::Predicate::ContractPredicateTrait as Predicate;
