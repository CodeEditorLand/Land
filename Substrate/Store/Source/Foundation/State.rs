//! # LibraryStore::Foundation::State: the state and I/O mechanics: discard, eval, replay, seal and snapshot
//!
//! Router for the state children; each child owns its contract.

#[path = "Codec.rs"]
pub mod Codec;

#[path = "Discard.rs"]
pub mod Discard;

#[path = "Eval.rs"]
pub mod Eval;

#[path = "Replay.rs"]
pub mod Replay;

#[path = "Seal.rs"]
pub mod Seal;

#[path = "Snapshot.rs"]
pub mod Snapshot;
