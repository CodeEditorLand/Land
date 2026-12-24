//! # LibraryStore::Build::Check::Run::Evidence::Corpus: corpus, publication, edit and turn-chain checks
//!
//! Router for the corpus children; each child owns its contract.

#[path = "Corpus_Redacted.rs"]
pub mod Corpus_Redacted;

#[path = "Every_Element_Publishes_And_Polls.rs"]
pub mod Every_Element_Publishes_And_Polls;

#[path = "Every_Landed_Edit_Is_A_Row.rs"]
pub mod Every_Landed_Edit_Is_A_Row;

#[path = "Turn_Chain_Consistent.rs"]
pub mod Turn_Chain_Consistent;
