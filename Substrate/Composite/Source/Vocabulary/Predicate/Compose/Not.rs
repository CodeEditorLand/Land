//! # Composite::Vocabulary::Predicate::Compose::Not: Not

/// Negate a predicate.
pub struct Struct(pub Box<dyn Predicate>);

pub mod ImplPredicate;

use crate::Vocabulary::Predicate::Contract::Predicate::Trait as Predicate;
