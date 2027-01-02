//! # Hosted::ExtensionCompatibility::Engine::Engine_Range_Allows_At: whether an engines.vscode range accepts a product version and date

/// Whether an `engines.vscode` range accepts a product version, mirroring VS
/// Code's `isEngineValid` range semantics.
pub fn Fn(
	Range: &str,

	ProductVersion: &str,

	ProductDate: Option<&str>,
) -> bool {
	Evaluate_Engine_Range_At(Range, ProductVersion, ProductDate).Is_Compatible()
}

use super::Evaluate_Engine_Range_At::Fn as Evaluate_Engine_Range_At;
