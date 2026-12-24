//! # LibraryStore::Build::Check::Run::Evidence: provenance, corpus, mining, round and consumer-publish checks
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Corpus` groups the corpus checks: `Corpus_Redacted`,
//!   `Every_Element_Publishes_And_Polls`, `Every_Landed_Edit_Is_A_Row` and
//!   `Turn_Chain_Consistent`.
//! - `Mining` groups the mining checks: `Candidate_Admitted_Has_Digests`,
//!   `Every_Motif_Is_Claimed_Or_Decided`,
//!   `Every_Round_Names_Input_And_State`, `Every_Tool_Names_Tables` and
//!   `Mining_Replay`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Evidence::<Child>`) remains valid.

pub mod Corpus;

pub mod Mining;

pub use Corpus::*;

pub use Mining::*;
