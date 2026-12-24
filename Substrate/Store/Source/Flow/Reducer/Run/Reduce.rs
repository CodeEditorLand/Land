//! # Reducer::Run::Reduce: reduce, collect and fold rows
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

#[path = "Reduce/Check_Run.rs"]
pub mod Check_Run;

#[path = "Reduce/Concept_Fold.rs"]
pub mod Concept_Fold;

#[path = "Reduce/Concept_Seal.rs"]
pub mod Concept_Seal;

#[path = "Reduce/Key_Collect.rs"]
pub mod Key_Collect;

#[path = "Reduce/Manifest_Derive_From_Rails.rs"]
pub mod Manifest_Derive_From_Rails;

#[path = "Reduce/Rail_Reduce.rs"]
pub mod Rail_Reduce;

#[path = "Reduce/S2_Reflow.rs"]
pub mod S2_Reflow;
