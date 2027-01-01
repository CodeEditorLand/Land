//! # Carrier::Ontology::SelfSolution::RealizationRow: realization plane rows
//!
//! ## Contract
//!
//! - RealizationPlane is a closed family (Define_Closed_Module!): LandRust,
//!   LandTypeScript, VSCodeRust, VSCodeNode, BuildSystem, ProductPlane (every
//!   required realization of the same canonical graph).
//! - RealizationLanguage is a closed family: Rust, TypeScript, Node, Mixed.
//! - Realization = Container<RealizationKind> carries RealizationID, Name,
//!   Plane, Language, Owner, Root, DescriptorID, lifecycle Status
//!   (NoticeStatus::Enum), Canonical notice identities it realizes,
//!   ProjectionIDs and the canonical Digest_Realization value.
//! - A realization with Status Missing/Stub/FallbackOnly/Disabled is unresolved
//!   and refuses the fixed point; every projection identity resolves in the
//!   SelfSolutionRegister.
//!
//! ## Limits
//!
//! - Row and predicates only; parity/conformance/fixed point live in the
//!   sibling owners.

crate::Define_Closed_Module!(
	RealizationPlane,
	Default = LandRust,
	LandRust,
	LandTypeScript,
	VSCodeRust,
	VSCodeNode,
	BuildSystem,
	ProductPlane
);

impl RealizationPlane::Enum {
	/// Whether this plane is a VS Code realization (Rust or Node).
	pub const fn Is_VSCode(self) -> bool {
		matches!(
			self,
			RealizationPlane::Enum::VSCodeRust
				| RealizationPlane::Enum::VSCodeNode
		)
	}

	/// Whether this plane is a Land realization (Rust or TypeScript).
	pub const fn Is_Land(self) -> bool {
		matches!(
			self,
			RealizationPlane::Enum::LandRust
				| RealizationPlane::Enum::LandTypeScript
		)
	}
}

crate::Define_Closed_Module!(
	RealizationLanguage,
	Default = Rust,
	Rust,
	TypeScript,
	Node,
	Mixed
);

impl RealizationLanguage::Enum {
	/// Whether this language is compiled ahead of time.
	pub const fn Is_Compiled(self) -> bool {
		matches!(
			self,
			RealizationLanguage::Enum::Rust
				| RealizationLanguage::Enum::TypeScript
		)
	}
}

/// Typed body row of one Realization Container.
pub mod RealizationRow {
	/// One realization row.
	#[derive(
		Debug,
		Clone,
		PartialEq,
		Eq,
		Default,
		serde::Serialize,
		serde::Deserialize,
	)]
	pub struct Struct {
		/// Stable realization identity.
		pub RealizationID: String,

		/// Canonical realization name.
		pub Name: String,

		/// Closed realization plane.
		pub Plane: super::RealizationPlane::Enum,

		/// Closed realization language.
		pub Language: super::RealizationLanguage::Enum,

		/// Owning crate/module/Element.
		pub Owner: String,

		/// Owning source root path.
		pub Root: String,

		/// Descriptor identity this realization realizes.
		pub DescriptorID: String,

		/// Canonical lifecycle status.
		pub Status: crate::NoticeStatus::Enum,

		/// Canonical notice identities this realization realizes.
		pub Canonical: Vec<String>,

		/// Projection identities emitted by this realization.
		pub ProjectionIDs: Vec<String>,

		/// Canonical digest over this realization row (own Digest excluded
		/// from computation).
		pub Digest: String,
	}
}

crate::Define_Container_Kind!(
	RealizationKind,
	"Realization",
	RealizationRow::Struct,
	super::Validation::Validate_Realization_Body
);

/// Canonical realization row: Realization = Container<RealizationKind>.
pub type Realization = crate::Container<RealizationKind>;

impl Realization {
	/// Builds one realization row and computes its canonical digest.
	pub fn New(
		RealizationID: &str,
		Name: &str,
		Plane: RealizationPlane::Enum,
		Language: RealizationLanguage::Enum,
		Owner: &str,
		Root: &str,
		DescriptorID: &str,
		Status: crate::NoticeStatus::Enum,
	) -> Self {
		let Body = RealizationRow::Struct {
			RealizationID: RealizationID.to_string(),
			Name: Name.to_string(),
			Plane,
			Language,
			Owner: Owner.to_string(),
			Root: Root.to_string(),
			DescriptorID: DescriptorID.to_string(),
			Status,
			Canonical: Vec::new(),
			ProjectionIDs: Vec::new(),
			Digest: String::new(),
		};

		let mut Row = Self::From_Body(RealizationID.to_string(), Body);

		Row.Refresh_Digest();

		Row
	}

	/// Adds one canonical notice identity when absent and refreshes the digest.
	pub fn With_Canonical(mut self, Canonical: &str) -> Self {
		if !self.Body.Canonical.iter().any(|Each| Each == Canonical) {
			self.Body.Canonical.push(Canonical.to_string());
		}
		self.Refresh_Digest();
		self
	}

	/// Adds one projection identity when absent and refreshes the digest.
	pub fn With_Projection(mut self, ProjectionID: &str) -> Self {
		if !self.Body.ProjectionIDs.iter().any(|Each| Each == ProjectionID) {
			self.Body.ProjectionIDs.push(ProjectionID.to_string());
		}
		self.Refresh_Digest();
		self
	}

	/// Sets the lifecycle status and refreshes the digest.
	pub fn With_Status(mut self, Status: crate::NoticeStatus::Enum) -> Self {
		self.Body.Status = Status;
		self.Refresh_Digest();
		self
	}

	/// Recomputes the canonical digest of this realization row.
	pub fn Refresh_Digest(&mut self) {
		self.Body.Digest = super::Digest::Digest_Realization(self);
	}

	/// Whether the realization is unresolved
	/// (Missing/Stub/FallbackOnly/Disabled).
	pub fn Is_Unresolved(&self) -> bool {
		matches!(
			self.Body.Status,
			crate::NoticeStatus::Enum::Missing
				| crate::NoticeStatus::Enum::Stub
				| crate::NoticeStatus::Enum::FallbackOnly
				| crate::NoticeStatus::Enum::Disabled
		)
	}

	/// Whether the realization is verified.
	pub fn Is_Verified(&self) -> bool {
		matches!(self.Body.Status, crate::NoticeStatus::Enum::Verified)
	}

	/// Whether this realization realizes one canonical notice identity.
	pub fn Realizes(&self, Canonical: &str) -> bool {
		self.Body.Canonical.iter().any(|Each| Each == Canonical)
	}

	/// Whether the realization digest equals its recomputed canonical digest.
	pub fn Digest_Holds(&self) -> bool {
		!self.Body.Digest.is_empty()
			&& self.Body.Digest == super::Digest::Digest_Realization(self)
	}
}
