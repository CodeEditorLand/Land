//! # Composite::Vocabulary::Predicate::Compose::Not: Not

use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;

/// Negate a predicate.
pub struct Struct(pub Box<dyn Predicate>);

pub mod ImplPredicate;
