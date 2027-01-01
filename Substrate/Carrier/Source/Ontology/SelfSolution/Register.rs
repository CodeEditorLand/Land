//! # Carrier::Ontology::SelfSolution::Register: the one typed self-solution register view
//!
//! ## Contract
//!
//! - SelfSolutionRegister = Container<SelfSolutionRegisterKind> is the ONE
//!   typed view over the self-solution rows keyed by NoticeID in ordered
//!   BBTreeMaps: Systems, Descriptors, Realizations, Projections, Solves,
//!   Realizes, FixedPoints, VerifyFixedPoints, Equivalences, Parities,
//!   Conformances, Certificates, Evidences, Scopes and ResidualGaps
//!   (Placeholder rows).
//! - Register_* insert or replace one row keyed by its identity; Get_* and *_Of
//!   look one row up; Counts measure the register in Container units. No
//!   parallel registry, cache or table exists.
//! - Every cross reference (descriptor to realization/projection, projection to
//!   realization, parity to realization, certificate to evidence, system to
//!   fixed point) resolves inside the register; validation lives in
//!   Validation::Validate_Register_Body.
//! - Residual gaps are explicit Placeholder Containers, never hidden absences.
//!
//! ## Limits
//!
//! - In-memory typed view only; persistence lives in Store::Derived and
//!   generation in Maintain.

/// Typed body row of one SelfSolutionRegister Container.
pub mod SelfSolutionRegisterRow {
	use bbtree::unsync::BBTreeMap;

	/// One self-solution register view row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Stable register identity.
		pub RegisterID: String,

		/// System identity of the register.
		pub SystemID: String,

		/// Descriptor identity of the register.
		pub DescriptorID: String,

		/// Exactness scope identity of the register.
		pub ScopeID: String,

		/// System root rows keyed by identity.
		pub Systems: BBTreeMap<String, super::super::Root::System>,

		/// System descriptor rows keyed by identity.
		pub Descriptors:
			BBTreeMap<String, super::super::Descriptor::SystemDescriptor>,

		/// Realization rows keyed by identity.
		pub Realizations:
			BBTreeMap<String, super::super::RealizationRow::Realization>,

		/// Projection descriptor rows keyed by identity.
		pub Projections: BBTreeMap<String, crate::Projection>,

		/// Solve rows keyed by identity.
		pub Solves: BBTreeMap<String, super::super::Operation::Solve>,

		/// Realize rows keyed by identity.
		pub Realizes: BBTreeMap<String, super::super::Operation::Realize>,

		/// Fixed point rows keyed by identity.
		pub FixedPoints: BBTreeMap<String, super::super::Stability::FixedPoint>,

		/// Fixed-point verification rows keyed by identity.
		pub VerifyFixedPoints:
			BBTreeMap<String, super::super::Operation::VerifyFixedPoint>,

		/// Equivalence rows keyed by identity.
		pub Equivalences:
			BBTreeMap<String, super::super::EquivalenceRow::Equivalence>,

		/// Parity rows keyed by identity.
		pub Parities: BBTreeMap<String, super::super::ParityRow::Parity>,

		/// Conformance rows keyed by identity.
		pub Conformances:
			BBTreeMap<String, super::super::ConformanceRow::Conformance>,

		/// Certificate rows keyed by identity.
		pub Certificates:
			BBTreeMap<String, super::super::CertificateRow::Certificate>,

		/// Evidence rows keyed by identity.
		pub Evidences: BBTreeMap<String, super::super::EvidenceRow::Evidence>,

		/// Scope rows keyed by identity.
		pub Scopes: BBTreeMap<String, super::super::Scope::Scope>,

		/// Explicit residual gap Placeholder rows.
		pub ResidualGaps: Vec<crate::Placeholder>,
	}
}

crate::Define_Container_Kind!(
	SelfSolutionRegisterKind,
	"SelfSolutionRegister",
	SelfSolutionRegisterRow::Struct,
	super::Validation::Validate_Register_Body
);

/// Canonical self-solution register view: SelfSolutionRegister =
/// Container<SelfSolutionRegisterKind>.
pub type SelfSolutionRegister = crate::Container<SelfSolutionRegisterKind>;

impl SelfSolutionRegister {
	/// Builds an empty canonical register view.
	pub fn New() -> Self {
		Self::From_Body(
			String::from("SelfSolutionRegister:Land"),
			SelfSolutionRegisterRow::Struct {
				RegisterID: String::from("SelfSolutionRegister:Land"),
				..SelfSolutionRegisterRow::Struct::default()
			},
		)
	}

	/// Registers one system root row.
	pub fn Register_System(&mut self, Row: super::Root::System) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Systems.insert(Key, Row);
	}

	/// Registers one descriptor row.
	pub fn Register_Descriptor(
		&mut self,

		Row: super::Descriptor::SystemDescriptor,
	) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Descriptors.insert(Key, Row);
	}

	/// Registers one realization row.
	pub fn Register_Realization(
		&mut self,

		Row: super::RealizationRow::Realization,
	) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Realizations.insert(Key, Row);
	}

	/// Registers one projection row.
	pub fn Register_Projection(&mut self, Row: crate::Projection) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Projections.insert(Key, Row);
	}

	/// Registers one solve row.
	pub fn Register_Solve(&mut self, Row: super::Operation::Solve) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Solves.insert(Key, Row);
	}

	/// Registers one realize row.
	pub fn Register_Realize(&mut self, Row: super::Operation::Realize) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Realizes.insert(Key, Row);
	}

	/// Registers one fixed point row.
	pub fn Register_FixedPoint(&mut self, Row: super::Stability::FixedPoint) {
		let Key = Row.Id().to_string();

		let _ = self.Body.FixedPoints.insert(Key, Row);
	}

	/// Registers one fixed-point verification row.
	pub fn Register_VerifyFixedPoint(
		&mut self,

		Row: super::Operation::VerifyFixedPoint,
	) {
		let Key = Row.Id().to_string();

		let _ = self.Body.VerifyFixedPoints.insert(Key, Row);
	}

	/// Registers one equivalence row.
	pub fn Register_Equivalence(
		&mut self,

		Row: super::EquivalenceRow::Equivalence,
	) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Equivalences.insert(Key, Row);
	}

	/// Registers one parity row.
	pub fn Register_Parity(&mut self, Row: super::ParityRow::Parity) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Parities.insert(Key, Row);
	}

	/// Registers one conformance row.
	pub fn Register_Conformance(
		&mut self,

		Row: super::ConformanceRow::Conformance,
	) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Conformances.insert(Key, Row);
	}

	/// Registers one certificate row.
	pub fn Register_Certificate(
		&mut self,

		Row: super::CertificateRow::Certificate,
	) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Certificates.insert(Key, Row);
	}

	/// Registers one evidence row.
	pub fn Register_Evidence(&mut self, Row: super::EvidenceRow::Evidence) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Evidences.insert(Key, Row);
	}

	/// Registers one scope row.
	pub fn Register_Scope(&mut self, Row: super::Scope::Scope) {
		let Key = Row.Id().to_string();

		let _ = self.Body.Scopes.insert(Key, Row);
	}

	/// Registers one explicit residual gap Placeholder row.
	pub fn Register_Residual_Gap(&mut self, Row: crate::Placeholder) {
		if !self.Body.ResidualGaps.iter().any(|Each| Each.Id() == Row.Id()) {
			self.Body.ResidualGaps.push(Row);
		}
	}

	/// Looks up one system row by identity.
	pub fn System_Of(&self, ID: &str) -> Option<&super::Root::System> {
		self.Body.Systems.get(ID)
	}

	/// Looks up one descriptor row by identity.
	pub fn Descriptor_Of(
		&self,

		ID: &str,
	) -> Option<&super::Descriptor::SystemDescriptor> {
		self.Body.Descriptors.get(ID)
	}

	/// Looks up one realization row by identity.
	pub fn Realization_Of(
		&self,

		ID: &str,
	) -> Option<&super::RealizationRow::Realization> {
		self.Body.Realizations.get(ID)
	}

	/// Looks up one projection row by identity.
	pub fn Projection_Of(&self, ID: &str) -> Option<&crate::Projection> {
		self.Body.Projections.get(ID)
	}

	/// Looks up one scope row by identity.
	pub fn Scope_Of(&self, ID: &str) -> Option<&super::Scope::Scope> {
		self.Body.Scopes.get(ID)
	}

	/// Looks up one certificate row by identity.
	pub fn Certificate_Of(
		&self,

		ID: &str,
	) -> Option<&super::CertificateRow::Certificate> {
		self.Body.Certificates.get(ID)
	}

	/// Number of unresolved residual gap Placeholder rows.
	pub fn Unresolved_Residual_Gap_Count(&self) -> u64 {
		self.Body
			.ResidualGaps
			.iter()
			.filter(|Each| Each.Is_Unresolved())
			.count() as u64
	}

	/// Total certificate count in Container units.
	pub fn Certificate_Count(&self) -> crate::ContainerCount {
		crate::ContainerCount::New(self.Body.Certificates.len() as u64)
	}
}

use bbtree::unsync::BBTreeMap;
