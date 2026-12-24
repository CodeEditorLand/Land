//! # LibraryStore::Knowledge::Evidence: the evidence declarations: candidates, concepts, fact kinds and mined motifs
//!
//! Router for the evidence children; each child owns its contract.

#[path = "Candidate.rs"]
pub mod Candidate;

#[path = "Concept.rs"]
pub mod Concept;

#[path = "FactKind.rs"]
pub mod FactKind;

#[path = "Mined.rs"]
pub mod Mined;
