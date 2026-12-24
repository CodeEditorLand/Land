//! # LibraryStore::Foundation::Contracts: the declared contracts every Store module reads: errors, families, references, specs and vocabulary
//!
//! Router for the contract children; each child owns its contract.

#[macro_use]
#[path = "Family.rs"]
pub mod Family;

#[path = "Error.rs"]
pub mod Error;

#[path = "Reference.rs"]
pub mod Reference;

#[path = "Spec.rs"]
pub mod Spec;

#[path = "Vocabulary.rs"]
pub mod Vocabulary;
