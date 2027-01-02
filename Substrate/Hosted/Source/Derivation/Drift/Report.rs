//! # Hosted::Derivation::Drift::Report: the result of one drift verification
//!
//! ## Contract
//!
//! - `Struct`: the drift result: every `Findings` row in deterministic
//!   order, one `Artifacts` state per declared output and the declared
//!   redb `Rows` with their expected/actual digests.
//! - `Is_Fresh` is true when no finding exists; `Messages` returns every
//!   finding detail; `Into_Result` converts the report into the
//!   `Result<(), String>` gate convention.
//!
//! ## Limits
//!
//! - Pure report value; verification lives in the sibling categories.

/// The result of one drift verification.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Struct {
	/// Every stale/missing/extra/certificate finding in deterministic order.
	pub Findings: Vec<Finding>,

	/// One state per declared output artifact.
	pub Artifacts: Vec<ArtifactState>,

	/// The declared redb row sets with their expected/actual digests.
	pub Rows: Vec<RowSet>,
}

pub mod Into_Result;

pub mod Is_Fresh;

pub mod Messages;

use super::Artifact::ArtifactState::Struct as ArtifactState;
use super::Finding::Struct as Finding;
use super::RowSet::Struct as RowSet;
