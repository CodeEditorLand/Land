//! # LibraryStore::Build::Check::Run::Evidence::Mining: candidate, motif, round, tool and mining-replay checks
//!
//! Router for the mining children; each child owns its contract.

#[path = "Candidate_Admitted_Has_Digests.rs"]
pub mod Candidate_Admitted_Has_Digests;

#[path = "Every_Motif_Is_Claimed_Or_Decided.rs"]
pub mod Every_Motif_Is_Claimed_Or_Decided;

#[path = "Every_Round_Names_Input_And_State.rs"]
pub mod Every_Round_Names_Input_And_State;

#[path = "Every_Tool_Names_Tables.rs"]
pub mod Every_Tool_Names_Tables;

#[path = "Mining_Replay.rs"]
pub mod Mining_Replay;
