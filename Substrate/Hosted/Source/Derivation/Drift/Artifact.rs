//! # Hosted::Derivation::Drift::Artifact: output artifact comparison and verification
//!
//! ## Contract
//!
//! - `State::Enum`: freshness state of one declared artifact path (`Fresh`,
//!   `Stale`, `Missing`, `Extra`); `ArtifactState::Struct`: one artifact
//!   compared against the bytes on disk with committed and fresh digests.
//! - `Compare_Outputs::Fn(Artifacts) -> Vec<ArtifactState>` compares each fresh
//!   rendered artifact with disk in parallel on the shared Hosted Rayon pool
//!   (sequential on wasm) and keeps declaration order.
//! - `Check_Artifacts::Fn(Artifacts) -> Vec<Emitted>` is the `Machine::Check`
//!   projection: `Changed` is true when the file is missing or stale.
//! - `Verify_Text::Fn(Subject, Committed, Fresh, Regen)` reports one
//!   `Kind::StaleOutput` finding for differing committed/fresh text.
//! - `Verify_Outputs::Fn(Root, Outputs, Scopes, Label, Regen)` reports
//!   `MissingOutput`, `StaleOutput` and `ExtraOutput` findings sorted and
//!   deduplicated through `Compare_Outputs` and the owned-scope walk.
//!
//! ## Limits
//!
//! - Read-only comparison; never writes files and never implements a hash
//!   (`Hosted::Digest` owns digests).

pub mod ArtifactState;

pub mod Check_Artifacts;

pub mod Compare_One;

pub mod Compare_Outputs;

pub mod Scope_Files;

pub mod State;

pub mod Verify_Outputs;

pub mod Verify_Text;
