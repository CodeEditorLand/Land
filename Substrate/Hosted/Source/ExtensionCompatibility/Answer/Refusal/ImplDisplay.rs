//! # Hosted::ExtensionCompatibility::Answer::Refusal::ImplDisplay: display one typed refusal reason

impl std::fmt::Display for super::Enum {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		match self {
			Self::EngineRangeUnparseable { Range } => {
				write!(
					Formatter,
					"engines.vscode range `{Range}` cannot be parsed"
				)
			},

			Self::ProductVersionUnparseable { Version } => {
				write!(
					Formatter,
					"product version `{Version}` cannot be parsed"
				)
			},

			Self::EngineRangeNotSpecific { Range } => {
				write!(
					Formatter,
					"engines.vscode range `{Range}` is not specific enough"
				)
			},

			Self::EngineMismatch { Range, Product } => {
				write!(
					Formatter,
					"extension requires `{Range}` but the product is `{Product}`"
				)
			},

			Self::ManifestFieldMissing { Field } => {
				write!(
					Formatter,
					"manifest field `{Field}` is missing or empty"
				)
			},

			Self::ManifestFieldInvalid { Field } => {
				write!(Formatter, "manifest field `{Field}` is invalid")
			},

			Self::ManifestFieldWrongType { Field } => {
				write!(Formatter, "manifest field `{Field}` has the wrong type")
			},

			Self::VersionNotSemver { Version } => {
				write!(Formatter, "extension version `{Version}` is not semver")
			},

			Self::PlatformMismatch { Extension, Host } => {
				write!(
					Formatter,
					"extension platform `{Extension}` does not match host `{Host}`"
				)
			},

			Self::PlatformUnsafe { Platform } => {
				write!(Formatter, "target platform `{Platform}` is not safe")
			},

			Self::ProposalNotDeclared { Proposal } => {
				write!(Formatter, "API proposal `{Proposal}` is not declared")
			},

			Self::ProposalNotGranted { Proposal } => {
				write!(Formatter, "API proposal `{Proposal}` is not granted")
			},

			Self::DependencyMissing { Extension } => {
				write!(
					Formatter,
					"extension dependency `{Extension}` is missing"
				)
			},

			Self::DependencyInvalid { Extension } => {
				write!(
					Formatter,
					"extension dependency `{Extension}` is invalid"
				)
			},

			Self::PinMismatch { Field, Expected, Actual } => {
				write!(
					Formatter,
					"built-in pin {Field} `{Expected}` does not match `{Actual}`"
				)
			},
		}
	}
}
