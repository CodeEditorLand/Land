//! # LibraryStore::Foundation: shared mechanics every Store module reads: family declarations, errors, seals, specs, vocabulary and snapshots
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.
//!
//! ## Categories
//!
//! - `Contracts` groups the declared contracts: `Error`, `Family`, `Reference`,
//!   `Spec` and `Vocabulary`.
//! - `State` groups the state and I/O mechanics: `Discard`, `Eval`, `Replay`,
//!   `Seal` and `Snapshot`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Foundation::<Child>`) remains valid.

#[macro_use]
pub mod Contracts;

pub mod Metadata;

pub mod State;

pub use Contracts::*;

pub use State::*;
