//! # Carrier::Ontology::SelfSolution::ConformanceRow: conformance checks and conformance rows
//!
//! ## Contract
//!
//! - ConformanceCheckKind is a closed family: DescriptorPresent,
//!   RealizationPresent, StatusResolved, ProjectionResolved, ProjectionDigest,
//!   CanonicalPresent, ScopeStratified.
//! - ConformanceCheck is one typed check row { CheckID, Kind, Required, Holds,
//!   Witness }.
//! - Conformance = Container<ConformanceKind> carries RealizationID,
//!   DescriptorID, ScopeID, the typed checks, Passed/Total ContainerCount,
//!   Holds and CertificateID. Holds is exactly Total > 0 && Passed == Total.
//! - Build_Conformance checks one realization against its descriptor,
//!   projections and scope: descriptor valid and digest-fresh, realization
//!   digest-fresh and non-empty, status resolved, every projection resolved and
//!   digest-fresh/idempotent, every canonical notice registered and the scope
//!   stratified with required rows. A stale digest or unresolved status refuses
//!   Holds.
//!
//! ## Limits
//!
//! - Conformance rows only; certificates and register assembly live in
//!   CertificateRow/Register.

crate::Define_Closed_Module!(
	ConformanceCheckKind,
	Default = DescriptorPresent,
	DescriptorPresent,
	RealizationPresent,
	StatusResolved,
	ProjectionResolved,
	ProjectionDigest,
	CanonicalPresent,
	ScopeStratified
);

/// One typed conformance check row.
pub mod ConformanceCheck {
	/// Typed conformance check row.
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
		/// Stable check identity.
		pub CheckID: String,

		/// Closed conformance check kind.
		pub Kind: super::ConformanceCheckKind::Enum,

		/// Whether the check is required for conformance.
		pub Required: bool,

		/// Whether the check holds.
		pub Holds: bool,

		/// Witness or failure detail.
		pub Witness: String,
	}
}

/// Typed body row of one Conformance Container.
pub mod ConformanceRow {
	/// One conformance row.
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
		/// Stable conformance identity.
		pub ConformanceID: String,

		/// Realization identity being checked.
		pub RealizationID: String,

		/// Descriptor identity the realization must conform to.
		pub DescriptorID: String,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Typed conformance checks.
		pub Checks: Vec<super::ConformanceCheck::Struct>,

		/// Passed required checks in Container units.
		pub Passed: crate::ContainerCount,

		/// Total required checks in Container units.
		pub Total: crate::ContainerCount,

		/// Whether every required check holds.
		pub Holds: bool,

		/// Certificate identity proving conformance (empty until certified).
		pub CertificateID: String,
	}
}

crate::Define_Container_Kind!(
	ConformanceKind,
	"Conformance",
	ConformanceRow::Struct,
	super::Validation::Validate_Conformance_Body
);

/// Canonical conformance row: Conformance = Container<ConformanceKind>.
pub type Conformance = crate::Container<ConformanceKind>;

impl Conformance {
	/// Projects the canonical ContainerCoverage measurement row over required
	/// checks.
	pub fn Check_Coverage(&self) -> Result<crate::ContainerCoverage, String> {
		crate::New_Coverage(
			&format!("Conformance:Coverage:{}", self.Id()),
			self.Body.Passed,
			self.Body.Total,
		)
		.map_err(|Why| Why.to_string())
	}
}

/// Builds the conformance row of one realization against its descriptor,
/// projections and scope.
pub fn Build_Conformance(
	Descriptor: &super::Descriptor::SystemDescriptor,
	Realization: &super::RealizationRow::Realization,
	Projections: &[crate::Projection],
	Scope: &super::Scope::Scope,
) -> Conformance {
	let Resolved: Vec<&crate::Projection> = Projections
		.iter()
		.filter(|Each| {
			Realization.Body.ProjectionIDs.iter().any(|ID| ID == Each.Id())
		})
		.collect();

	let Projection_Resolved = !Realization.Body.ProjectionIDs.is_empty()
		&& Resolved.len() == Realization.Body.ProjectionIDs.len();

	let Projection_Digest = Projection_Resolved
		&& Resolved
			.iter()
			.all(|Each| super::Projection::Is_Projection_Stable(Each));

	let Canonical_Present = !Realization.Body.Canonical.is_empty()
		&& Realization
			.Body
			.Canonical
			.iter()
			.all(|Each| Descriptor.Body.Registry.Contains(Each));

	let Scope_Stratified = Scope.Stratified()
		&& Scope.Body.Required.iter().any(|Each| Each.Required);

	let Checks: Vec<super::ConformanceCheck::Struct> = vec![
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:DescriptorPresent"),
			Kind: super::ConformanceCheckKind::Enum::DescriptorPresent,
			Required: true,
			Holds: !Descriptor.Body.DescriptorID.is_empty()
				&& Descriptor.Body.Registry.Len() > 0
				&& Descriptor.Digest_Holds(),
			Witness: format!(
				"descriptor {} with {} type(s)",
				Descriptor.Body.DescriptorID,
				Descriptor.Body.Registry.Len()
			),
		},
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:RealizationPresent"),
			Kind: super::ConformanceCheckKind::Enum::RealizationPresent,
			Required: true,
			Holds: !Realization.Body.RealizationID.is_empty()
				&& !Realization.Body.Owner.is_empty()
				&& Realization.Digest_Holds(),
			Witness: format!(
				"realization {} owned by {}",
				Realization.Body.RealizationID, Realization.Body.Owner
			),
		},
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:StatusResolved"),
			Kind: super::ConformanceCheckKind::Enum::StatusResolved,
			Required: true,
			Holds: !Realization.Is_Unresolved(),
			Witness: format!("status {}", Realization.Body.Status.As_Str()),
		},
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:ProjectionResolved"),
			Kind: super::ConformanceCheckKind::Enum::ProjectionResolved,
			Required: true,
			Holds: Projection_Resolved,
			Witness: format!(
				"{} of {} projection(s) resolved",
				Resolved.len(),
				Realization.Body.ProjectionIDs.len()
			),
		},
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:ProjectionDigest"),
			Kind: super::ConformanceCheckKind::Enum::ProjectionDigest,
			Required: true,
			Holds: Projection_Digest,
			Witness: String::from(
				"every resolved projection is idempotent with a non-empty digest",
			),
		},
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:CanonicalPresent"),
			Kind: super::ConformanceCheckKind::Enum::CanonicalPresent,
			Required: true,
			Holds: Canonical_Present,
			Witness: format!(
				"{} canonical notice(s) registered",
				Realization.Body.Canonical.len()
			),
		},
		super::ConformanceCheck::Struct {
			CheckID: String::from("Conformance:ScopeStratified"),
			Kind: super::ConformanceCheckKind::Enum::ScopeStratified,
			Required: true,
			Holds: Scope_Stratified,
			Witness: format!(
				"scope {} meta {} object {}",
				Scope.Body.ScopeID,
				Scope.Body.MetaLevel,
				Scope.Body.ObjectLevel
			),
		},
	];

	let Total = Checks.iter().filter(|Each| Each.Required).count() as u64;

	let Passed =
		Checks.iter().filter(|Each| Each.Required && Each.Holds).count() as u64;

	let Holds = Total > 0 && Passed == Total;

	let ID = format!("Conformance:{}", Realization.Body.RealizationID);

	Conformance::From_Body(
		ID.clone(),
		ConformanceRow::Struct {
			ConformanceID: ID,
			RealizationID: Realization.Body.RealizationID.clone(),
			DescriptorID: Descriptor.Body.DescriptorID.clone(),
			ScopeID: Scope.Body.ScopeID.clone(),
			Checks,
			Passed: crate::ContainerCount::New(Passed),
			Total: crate::ContainerCount::New(Total),
			Holds,
			CertificateID: String::new(),
		},
	)
}
