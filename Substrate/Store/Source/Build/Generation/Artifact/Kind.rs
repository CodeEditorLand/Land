//! # LibraryStore::Build::Generation::Artifact::Kind: one artifact kind the generic machine drives

/// One artifact kind the generic machine drives.
pub trait ArtifactKindTrait {
	/// The typed generator input (facts, ledgers, assembly records).
	type Input;

	/// The planned artifact identity and paths.
	type Plan;

	/// Build the plan from the typed input.
	///
	/// # Errors
	///
	/// Returns the generator's refusal.
	fn Plan(&self, Input: &Self::Input) -> Result<Self::Plan, String>;

	/// Derive the typed model from the plan.
	///
	/// # Errors
	///
	/// Returns the generator's refusal.
	fn Model(&self, Plan: &Self::Plan) -> Result<String, String>;

	/// Render the artifact text from the model and the current text.
	///
	/// # Errors
	///
	/// Returns the renderer's refusal.
	fn Render(
		&self,

		Plan: &Self::Plan,

		Model: &str,

		Current: &str,
	) -> Result<String, String>;

	/// Verify the rendered text parses and passes the artifact checks.
	///
	/// # Errors
	///
	/// Returns the verifier's refusal.
	fn Verify(&self, Plan: &Self::Plan, Text: &str) -> Result<(), String>;

	/// The output path relative to the Land root.
	fn Target(&self, Plan: &Self::Plan) -> String;

	/// The provenance producer stamped on the output.
	fn Producer(&self) -> &'static str;
}

use super::*;
