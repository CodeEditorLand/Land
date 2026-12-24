//! # LibraryStore::Test::State::Replay: replay derives the delta rows and final state
//!
//! ## Contract
//!
//! - `State::Replay::Fn(<Start>, <Steps>) -> Result` MUST derive one delta per
//!   step with chained versions, before/after digests and dirty flags, and
//!   return the final state with the same key.
//! - Every derived delta MUST pass `Delta::Validate`.
//! - `Delta::Validate` MUST refuse a delta that does not advance its version
//!   (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Covers a single document key and two-step replay; it does not cover
//!   concurrent edits or multi-document stores.
//! - No store file is opened; only pure `State`/`Delta` functions are tested.

#[path = "Replay/a_delta_must_advance_its_version.rs"]
pub mod a_delta_must_advance_its_version;

#[path = "Replay/replay_derives_the_delta_rows_and_final_state.rs"]
pub mod replay_derives_the_delta_rows_and_final_state;
