//! # Hosted::Stage::Cache::Verification: the one verification pass-outcome layout
//!
//! ## Contract
//!
//! - `Schema`: the shared verification outcome schema tag
//!   (`land.verification-outcome/1`) folded into every identity and pass
//!   digest.
//! - `Outcome_At(Stage, Name)`: the virtual stage-cache output identity
//!   `Verification.<Stage>.<Name>` through
//!   `Hosted::Derivation::Output_Identity_At`.
//! - `Outcome_Digest(Stage, Name)`: canonical pass-outcome digest
//!   `Hosted::Digest::Parts(&[Schema, Stage, Name, "pass"])` through the
//!   retained `Hosted::Stage::Digest_Parts` view.
//! - `Pass_Output(Stage, Name)`: the single virtual pass-outcome row `Output {
//!   At: Outcome_At(..), Digest: Outcome_Digest(..) }`.
//! - `MUST` be the one layout owner for `Validate::Incremental`,
//!   `Scenario::Cache` and every verification outcome cache; consumers delegate
//!   instead of repeating the schema tag, row identity or digest material.
//!
//! ## Limits
//!
//! - Pure value construction only; probing/recording stays with
//!   `Hosted::Stage::Cache::{Probe, Record}` and the caller's stage identity.

/// Schema tag folded into every verification identity and outcome digest.
pub const Schema: &str = "land.verification-outcome/1";

/// The virtual stage-cache row location of one pass outcome.
pub fn Outcome_At(Stage: &str, Name: &str) -> String {
	crate::Derivation::Output_Identity_At(&format!(
		"Verification.{Stage}.{Name}"
	))
}

/// Canonical pass-outcome digest for `Stage`/`Name`.
pub fn Outcome_Digest(Stage: &str, Name: &str) -> String {
	crate::Digest::Parts::Fn(&[Schema, Stage, Name, "pass"])
}

/// The single recorded pass-outcome row for `Stage`/`Name`.
pub fn Pass_Output(Stage: &str, Name: &str) -> super::Output {
	super::Output {
		At: Outcome_At(Stage, Name),

		Digest: Outcome_Digest(Stage, Name),
	}
}
