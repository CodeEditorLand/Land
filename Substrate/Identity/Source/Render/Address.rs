//! # Identity::Render::Address: the axes a name needs and a build cannot derive
//!
//! ## Contract
//!
//! - `RenderAddress` carries the five readable axes of one build address:
//!   `Form`, `Edition`, `Evaluation`, `Target` and `ArtifactRole`.
//! - `MUST` state every axis explicitly; no axis has a default (mechanism: type
//!   requires all five fields).
//! - `MUST` hold each axis as a word from the standard rather than deriving it
//!   from the record.
//!
//! ## Limits
//!
//! - Does not validate that an axis is one of the standard's words; each field
//!   is a plain `String` so the set can grow with the standard.
//! - Does not keep these axes inside the sealed record; the caller supplies
//!   them at render time so a name never moves a build key.

/// The readable axes of one build address.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RenderAddress {
	/// Desktop, Server, Agent, Web, CLI or Library.
	pub Form: String,

	/// Stock, Native, Hybrid or Custom.
	pub Edition: String,

	/// Reference, Candidate, Mock, Probe or Release.
	pub Evaluation: String,

	/// The target triple the build was made for.
	pub Target: String,

	/// Installer, Portable, Executable, Symbols, Manifest, SBOM, Provenance,
	/// EvaluationReport or Delta.
	pub ArtifactRole: String,
}

// Carrier subject Kind for one render address row.
Carrier::Define_Container_Kind!(
	RenderAddressKind,
	"IdentityRenderAddress",
	RenderAddress
);

/// Canonical Container row carrying one render address row as its Body.
pub type RenderAddressContainer = Carrier::Container<RenderAddressKind>;

/// Canonical Item-role alias for one render address row Container row.
pub type RenderAddressNotice = Carrier::Notice<RenderAddressKind>;

impl RenderAddress {
	/// Wraps one render address row in one canonical Container row.
	pub fn Into_Container(
		&self,

		NoticeID: impl Into<String>,
	) -> RenderAddressContainer {
		RenderAddressContainer::From_Body(NoticeID.into(), self.clone())
	}
}
