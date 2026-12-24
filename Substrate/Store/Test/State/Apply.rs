//! # LibraryStore::Test::State::Apply: apply one delta to a state
//!
//! ## Contract
//!
//! - `State::Apply::Fn(<State>, <Delta>) -> Result` MUST advance the version,
//!   set the content digest to `AfterDigest` and set `Dirty` from `DirtyTo`
//!   when the delta is valid.
//! - `State::Apply::Fn` MUST refuse a delta for another state, a stale version
//!   and a mismatched before-digest (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Covers a single document key; it does not cover concurrent edits or
//!   multi-document stores.
//! - No store file is opened; only pure `State`/`Delta` functions are tested.

pub mod replay_edit_dirty_save_clean;

pub mod apply_refuses_a_delta_for_another_state;
