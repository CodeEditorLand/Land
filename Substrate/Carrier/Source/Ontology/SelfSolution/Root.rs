//! # Carrier::Ontology::SelfSolution::Root: the System root Container row
//!
//! ## Contract
//!
//! - System = Container<SystemKind> is the root system row of the
//!   self-solution: SystemID, Name, stratified MetaLevel/ObjectLevel,
//!   DescriptorID, ScopeID, Realizations, Projections, FixedPointID,
//!   CertificateIDs and ResidualGaps.
//! - Every referenced identity resolves in the SelfSolutionRegister; residual
//!   gaps are explicit Placeholder identities, never hidden absences.
//! - The System row is stratified: MetaLevel == ObjectLevel + 1; the system
//!   describes itself through a meta-level SystemDescriptor, never by
//!   impredicative self-containment.
//!
//! ## Limits
//!
//! - Root row only; assembly, fixed point and exactness live in
//!   Register/Operation/Report.

/// Typed body row of one System root Container.
pub mod SystemRow {
	/// One system root row.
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
		/// Stable system identity.
		pub SystemID: String,

		/// Canonical system name.
		pub Name: String,

		/// Meta-level n+1 of the system descriptor.
		pub MetaLevel: u8,

		/// Object-level n of the system realizations.
		pub ObjectLevel: u8,

		/// Descriptor identity describing this system.
		pub DescriptorID: String,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Realization identities of this system.
		pub Realizations: Vec<String>,

		/// Projection identities of this system.
		pub Projections: Vec<String>,

		/// Fixed point identity of this system.
		pub FixedPointID: String,

		/// Certificate identities proving this system.
		pub CertificateIDs: Vec<String>,

		/// Explicit residual gap Placeholder identities.
		pub ResidualGaps: Vec<String>,
	}
}

crate::Define_Container_Kind!(
	SystemKind,
	"System",
	SystemRow::Struct,
	super::Validation::Validate_System_Body
);

/// Canonical system root row: System = Container<SystemKind>.
pub type System = crate::Container<SystemKind>;

impl System {
	/// Builds one stratified system root row (MetaLevel 1 describes ObjectLevel
	/// 0).
	pub fn New(
		SystemID: &str,
		Name: &str,
		DescriptorID: &str,
		ScopeID: &str,
	) -> Self {
		Self::From_Body(
			SystemID.to_string(),
			SystemRow::Struct {
				SystemID: SystemID.to_string(),
				Name: Name.to_string(),
				MetaLevel: 1,
				ObjectLevel: 0,
				DescriptorID: DescriptorID.to_string(),
				ScopeID: ScopeID.to_string(),
				..SystemRow::Struct::default()
			},
		)
	}

	/// Adds one realization identity when absent.
	pub fn With_Realization(mut self, RealizationID: &str) -> Self {
		if !self.Body.Realizations.iter().any(|Each| Each == RealizationID) {
			self.Body.Realizations.push(RealizationID.to_string());
		}
		self
	}

	/// Adds one projection identity when absent.
	pub fn With_Projection(mut self, ProjectionID: &str) -> Self {
		if !self.Body.Projections.iter().any(|Each| Each == ProjectionID) {
			self.Body.Projections.push(ProjectionID.to_string());
		}
		self
	}

	/// Sets the fixed point identity.
	pub fn With_FixedPoint(mut self, FixedPointID: &str) -> Self {
		self.Body.FixedPointID = FixedPointID.to_string();
		self
	}

	/// Adds one certificate identity when absent.
	pub fn With_Certificate(mut self, CertificateID: &str) -> Self {
		if !self.Body.CertificateIDs.iter().any(|Each| Each == CertificateID) {
			self.Body.CertificateIDs.push(CertificateID.to_string());
		}
		self
	}

	/// Adds one residual gap Placeholder identity when absent.
	pub fn With_Residual_Gap(mut self, PlaceholderID: &str) -> Self {
		if !self.Body.ResidualGaps.iter().any(|Each| Each == PlaceholderID) {
			self.Body.ResidualGaps.push(PlaceholderID.to_string());
		}
		self
	}

	/// Whether the system is stratified (meta-level n+1 describes object-level
	/// n).
	pub fn Stratified(&self) -> bool {
		self.Body.MetaLevel == self.Body.ObjectLevel.saturating_add(1)
	}
}
