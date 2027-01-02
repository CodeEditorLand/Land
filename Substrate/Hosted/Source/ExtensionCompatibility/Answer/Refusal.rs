//! # Hosted::ExtensionCompatibility::Answer::Refusal: one typed refusal reason

/// One typed refusal reason.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Enum {
	/// `engines.vscode` is not a range the VS Code grammar accepts.
	EngineRangeUnparseable { Range: String },

	/// The product version supplied to an engine check cannot be parsed.
	ProductVersionUnparseable { Version: String },

	/// The range omits a required major (or major+minor for `0.x`).
	EngineRangeNotSpecific { Range: String },

	/// The product version does not satisfy the engine range.
	EngineMismatch { Range: String, Product: String },

	/// A required VSIX manifest field is absent, non-string or empty.
	ManifestFieldMissing { Field: &'static str },

	/// A VSIX manifest field is not safe to become part of an install path.
	ManifestFieldInvalid { Field: &'static str },

	/// A manifest field has the wrong JSON type.
	ManifestFieldWrongType { Field: &'static str },

	/// The extension version is not semver-compatible.
	VersionNotSemver { Version: String },

	/// The extension's target platform does not match the host platform.
	PlatformMismatch { Extension: String, Host: String },

	/// The requested/declared target platform is not a safe platform spelling.
	PlatformUnsafe { Platform: String },

	/// The extension uses an API proposal it does not declare.
	ProposalNotDeclared { Proposal: String },

	/// The extension declares an API proposal the product does not grant it.
	ProposalNotGranted { Proposal: String },

	/// A required extension dependency is not installed.
	DependencyMissing { Extension: String },

	/// A dependency entry is not a valid extension identifier.
	DependencyInvalid { Extension: String },

	/// A built-in pin disagrees with the staged manifest.
	PinMismatch { Field: &'static str, Expected: String, Actual: String },
}

pub mod ImplDisplay;
