//! # Carrier::Ontology::SelfSolution::Descriptor: the SystemDescriptor Container row
//!
//! ## Contract
//!
//! - SystemDescriptor = Container<SystemDescriptorKind> is the meta-level n+1
//!   self-description row: DescriptorID, Name, stratified
//!   MetaLevel/ObjectLevel, ScopeID, the canonical Ontology TypeRegistry of
//!   every described type, typed TypeRelation rows, RealizationIDs,
//!   ProjectionIDs and the canonical Digest over the row (Digest_Descriptor,
//!   own Digest field excluded).
//! - RealizationIDs and ProjectionIDs are the canonical row identities the
//!   descriptor requires; they are derived from the realization and projection
//!   rows, never hand-maintained tables.
//! - A descriptor is exact only when its registry is valid, its relations
//!   resolve, its levels are stratified (MetaLevel == ObjectLevel + 1) and its
//!   Digest equals the recomputed digest.
//!
//! ## Limits
//!
//! - Descriptor row only; registry validation lives in Ontology::Validation,
//!   realization and fixed point assembly live in Operation/Register.

/// Typed body row of one SystemDescriptor Container.
pub mod SystemDescriptorRow {
	/// One system descriptor row.
	#[derive(Debug, Clone, PartialEq, Eq)]
	pub struct Struct {
		/// Stable descriptor identity.
		pub DescriptorID: String,

		/// Canonical descriptor name.
		pub Name: String,

		/// Meta-level n+1 that describes the object-level rows.
		pub MetaLevel: u8,

		/// Object-level n described by the meta-level.
		pub ObjectLevel: u8,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Canonical Ontology registry of every described type.
		pub Registry: super::super::super::Registry::TypeRegistry,

		/// Typed descriptor-level relations (Link rows over TypeIDs).
		pub Relations:
			Vec<super::super::super::Relations::TypeRelationRow::Struct>,

		/// Realization identities required by this descriptor.
		pub RealizationIDs: Vec<String>,

		/// Projection identities required by this descriptor.
		pub ProjectionIDs: Vec<String>,

		/// Canonical digest over the descriptor row (own Digest field
		/// excluded).
		pub Digest: String,
	}
}

crate::Define_Container_Kind!(
	SystemDescriptorKind,
	"SystemDescriptor",
	SystemDescriptorRow::Struct,
	super::Validation::Validate_SystemDescriptor_Body
);

/// Canonical system descriptor row: SystemDescriptor =
/// Container<SystemDescriptorKind>.
pub type SystemDescriptor = crate::Container<SystemDescriptorKind>;

impl SystemDescriptor {
	/// Builds one stratified descriptor (MetaLevel 1 describes ObjectLevel 0)
	/// from a registry.
	pub fn New(
		DescriptorID: &str,

		Name: &str,

		ScopeID: &str,

		Registry: super::super::Registry::TypeRegistry,
	) -> Self {
		let Body = SystemDescriptorRow::Struct {
			DescriptorID: DescriptorID.to_string(),

			Name: Name.to_string(),

			MetaLevel: 1,

			ObjectLevel: 0,

			ScopeID: ScopeID.to_string(),

			Registry,

			Relations: Vec::new(),

			RealizationIDs: Vec::new(),

			ProjectionIDs: Vec::new(),

			Digest: String::new(),
		};

		let mut Row = Self::From_Body(DescriptorID.to_string(), Body);

		Row.Refresh_Digest();

		Row
	}

	/// Adds one descriptor-level relation and refreshes the digest.
	pub fn With_Relation(
		mut self,

		Relation: super::super::Relations::TypeRelationRow::Struct,
	) -> Self {
		self.Body.Relations.push(Relation);

		self.Refresh_Digest();

		self
	}

	/// Adds one required realization identity when absent and refreshes the
	/// digest.
	pub fn With_Realization(mut self, RealizationID: &str) -> Self {
		if !self.Body.RealizationIDs.iter().any(|Each| Each == RealizationID) {
			self.Body.RealizationIDs.push(RealizationID.to_string());
		}

		self.Refresh_Digest();

		self
	}

	/// Adds one required projection identity when absent and refreshes the
	/// digest.
	pub fn With_Projection(mut self, ProjectionID: &str) -> Self {
		if !self.Body.ProjectionIDs.iter().any(|Each| Each == ProjectionID) {
			self.Body.ProjectionIDs.push(ProjectionID.to_string());
		}

		self.Refresh_Digest();

		self
	}

	/// Recomputes the canonical digest of this descriptor row.
	pub fn Refresh_Digest(&mut self) {
		self.Body.Digest = super::Digest::Digest_Descriptor(self);
	}

	/// Whether the descriptor is stratified (meta-level n+1 describes
	/// object-level n).
	pub fn Stratified(&self) -> bool {
		self.Body.MetaLevel == self.Body.ObjectLevel.saturating_add(1)
	}

	/// Number of described types in the canonical registry.
	pub fn Type_Count(&self) -> usize { self.Body.Registry.Len() }

	/// Number of required realizations.
	pub fn Realization_Count(&self) -> usize { self.Body.RealizationIDs.len() }

	/// Number of required projections.
	pub fn Projection_Count(&self) -> usize { self.Body.ProjectionIDs.len() }

	/// Whether the descriptor digest equals its recomputed canonical digest.
	pub fn Digest_Holds(&self) -> bool {
		!self.Body.Digest.is_empty()
			&& self.Body.Digest == super::Digest::Digest_Descriptor(self)
	}
}
