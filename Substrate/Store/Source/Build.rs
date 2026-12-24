//! # LibraryStore::Build: the build-side machinery: emitters, projections, generation, plans, manifests, freezes, locks, verification and checks
//!
//! ## Limits
//!
//! - Declaration file only; each child owns its contract and its rows.

pub mod Check;

pub mod Emit;

pub mod Freeze;

pub mod Generation;

pub mod Lock;

pub mod Manifest;

pub mod Migration;

pub mod Model;

pub mod Plan;

pub mod Projector;

pub mod Verifier;
