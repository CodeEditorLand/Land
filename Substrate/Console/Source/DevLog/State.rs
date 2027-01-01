//! # DevLog::State: process-wide caches and dedup state
//!
//! ## Contract
//!
//! - `DedupState::StateDedupState` holds the last key and its collapsed count.
//! - `Dedup::Const` is the process-global dedup buffer.
//! - `Cache` holds the sampled `Trace` tag list, short-mode flag and app-data
//!   prefix.

pub mod DedupState;

pub mod Dedup;

pub mod Cache;
