//! # Carrier::Ontology::SelfSolution::Operation: Solve, Realize and VerifyFixedPoint rows and functions
//!
//! ## Contract
//!
//! - Solve = Container<SolveKind> is the pure solve result for one
//!   SystemDescriptor: DescriptorID, ScopeID, Required count, planned
//!   ProjectionIDs, Status and canonical Digest.
//! - Realize = Container<RealizeKind> is the pure realization result for one
//!   Projection: the ProjectionID, RealizationID, Target, Digest, Idempotent
//!   flag and Status.
//! - VerifyFixedPoint = Container<VerifyFixedPointKind> records one fixed-point
//!   verification: DescriptorDigest, RealizedDigest, Equivalent, Holds,
//!   FixedPointID, CertificateID and Status.
//! - Realize_Descriptor projects a SystemDescriptor through its realization and
//!   projection rows into the realized descriptor; Verify_Fixed_Point compares
//!   Digest_Descriptor(Descriptor) with
//!   Digest_Descriptor(Realize_Descriptor(...)) and refuses any digest
//!   mismatch, unresolved realization, unstable projection or residual gap. The
//!   check fails closed.
//! - Operations are pure functions over Container rows; no I/O, no clock, no
//!   mutation.
//!
//! ## Limits
//!
//! - Pure operations only; persistence and gate wiring stay with Store::Derived
//!   and Maintain.

/// Typed body row of one Solve Container.
pub mod SolveRow {
	/// One solve row.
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
		/// Stable solve identity.
		pub SolveID: String,

		/// Descriptor identity being solved.
		pub DescriptorID: String,

		/// Exactness scope identity.
		pub ScopeID: String,

		/// Required projection count in Container units.
		pub Required: crate::ContainerCount,

		/// Planned projection identities.
		pub ProjectionIDs: Vec<String>,

		/// Canonical lifecycle status.
		pub Status: crate::NoticeStatus::Enum,

		/// Canonical digest over this solve row (own Digest excluded from
		/// computation).
		pub Digest: String,
	}
}

crate::Define_Container_Kind!(
	SolveKind,
	"Solve",
	SolveRow::Struct,
	super::Validation::Validate_Solve_Body
);

/// Canonical solve row: Solve = Container<SolveKind>.
pub type Solve = crate::Container<SolveKind>;

impl Solve {
	/// Solves one descriptor into its projection plan and computes the
	/// canonical digest.
	pub fn New(Descriptor: &super::Descriptor::SystemDescriptor) -> Self {
		let mut ProjectionIDs: Vec<String> =
			Descriptor.Body.ProjectionIDs.clone();

		ProjectionIDs.sort();

		let ID = format!("Solve:{}", Descriptor.Body.DescriptorID);

		let Body = SolveRow::Struct {
			SolveID: ID.clone(),
			DescriptorID: Descriptor.Body.DescriptorID.clone(),
			ScopeID: Descriptor.Body.ScopeID.clone(),
			Required: crate::ContainerCount::New(ProjectionIDs.len() as u64),
			ProjectionIDs,
			Status: crate::NoticeStatus::Enum::Described,
			Digest: String::new(),
		};

		let mut Row = Self::From_Body(ID, Body);

		Row.Body.Digest = super::Digest::Digest_Solve(&Row);

		Row
	}

	/// Number of planned projections.
	pub fn Plan_Count(&self) -> usize { self.Body.ProjectionIDs.len() }
}

/// Typed body row of one Realize Container.
pub mod RealizeRow {
	/// One realize row.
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
		/// Stable realize identity.
		pub RealizeID: String,

		/// Projection identity being realized.
		pub ProjectionID: String,

		/// Realization identity emitting the projection.
		pub RealizationID: String,

		/// Emitted target artifact identity.
		pub Target: String,

		/// Content digest of the emitted projection.
		pub Digest: String,

		/// Whether the realization is idempotent.
		pub Idempotent: bool,

		/// Canonical lifecycle status.
		pub Status: crate::NoticeStatus::Enum,
	}
}

crate::Define_Container_Kind!(
	RealizeKind,
	"Realize",
	RealizeRow::Struct,
	super::Validation::Validate_Realize_Body
);

/// Canonical realize row: Realize = Container<RealizeKind>.
pub type Realize = crate::Container<RealizeKind>;

impl Realize {
	/// Realizes one projection row under its owning realization identity.
	pub fn From_Projection(
		Projection: &crate::Projection,
		RealizationID: &str,
	) -> Self {
		let ID = format!("Realize:{}", Projection.Id());

		let Body = RealizeRow::Struct {
			RealizeID: ID.clone(),
			ProjectionID: Projection.Id().to_string(),
			RealizationID: RealizationID.to_string(),
			Target: Projection.Body.Target.clone(),
			Digest: Projection.Body.Digest.clone(),
			Idempotent: Projection.Body.Idempotent,
			Status: crate::NoticeStatus::Enum::Described,
		};

		Self::From_Body(ID, Body)
	}

	/// Whether the realization is idempotent and carries a non-empty digest.
	pub fn Is_Stable(&self) -> bool {
		self.Body.Idempotent && !self.Body.Digest.trim().is_empty()
	}
}

/// Typed body row of one VerifyFixedPoint Container.
pub mod VerifyFixedPointRow {
	/// One fixed-point verification row.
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
		/// Stable verification identity.
		pub VerifyID: String,

		/// System identity being verified.
		pub SystemID: String,

		/// Descriptor identity being verified.
		pub DescriptorID: String,

		/// Canonical digest of the declared descriptor.
		pub DescriptorDigest: String,

		/// Canonical digest of the realized descriptor.
		pub RealizedDigest: String,

		/// Whether both digests are equal.
		pub Equivalent: bool,

		/// Whether the fixed point holds (equivalent, resolved and gap-free).
		pub Holds: bool,

		/// Fixed point identity produced by this verification.
		pub FixedPointID: String,

		/// Certificate identity produced by this verification.
		pub CertificateID: String,

		/// Canonical lifecycle status.
		pub Status: crate::NoticeStatus::Enum,
	}
}

crate::Define_Container_Kind!(
	VerifyFixedPointKind,
	"VerifyFixedPoint",
	VerifyFixedPointRow::Struct,
	super::Validation::Validate_VerifyFixedPoint_Body
);

/// Canonical fixed-point verification row: VerifyFixedPoint =
/// Container<VerifyFixedPointKind>.
pub type VerifyFixedPoint = crate::Container<VerifyFixedPointKind>;

impl VerifyFixedPoint {
	/// Builds one verification row.
	#[allow(clippy::too_many_arguments)]
	pub fn New(
		VerifyID: &str,
		SystemID: &str,
		DescriptorID: &str,
		DescriptorDigest: &str,
		RealizedDigest: &str,
		Equivalent: bool,
		Holds: bool,
		FixedPointID: &str,
		CertificateID: &str,
	) -> Self {
		Self::From_Body(
			VerifyID.to_string(),
			VerifyFixedPointRow::Struct {
				VerifyID: VerifyID.to_string(),
				SystemID: SystemID.to_string(),
				DescriptorID: DescriptorID.to_string(),
				DescriptorDigest: DescriptorDigest.to_string(),
				RealizedDigest: RealizedDigest.to_string(),
				Equivalent,
				Holds,
				FixedPointID: FixedPointID.to_string(),
				CertificateID: CertificateID.to_string(),
				Status: crate::NoticeStatus::Enum::Described,
			},
		)
	}
}

/// Projects one SystemDescriptor through its realization and projection rows
/// into the realized descriptor.
pub fn Realize_Descriptor(
	Descriptor: &super::Descriptor::SystemDescriptor,
	Realizations: &[super::RealizationRow::Realization],
	Projections: &[crate::Projection],
) -> super::Descriptor::SystemDescriptor {
	let mut RealizationIDs: Vec<String> = Realizations
		.iter()
		.map(|Each| Each.Body.RealizationID.clone())
		.collect();

	RealizationIDs.sort();

	let mut ProjectionIDs: Vec<String> =
		Projections.iter().map(|Each| Each.Id().to_string()).collect();

	ProjectionIDs.sort();

	let mut Realized = super::Descriptor::SystemDescriptor::New(
		&Descriptor.Body.DescriptorID,
		&Descriptor.Body.Name,
		&Descriptor.Body.ScopeID,
		Descriptor.Body.Registry.clone(),
	);

	Realized.Body.MetaLevel = Descriptor.Body.MetaLevel;

	Realized.Body.ObjectLevel = Descriptor.Body.ObjectLevel;

	Realized.Body.Relations = Descriptor.Body.Relations.clone();

	for ID in &RealizationIDs {
		Realized = Realized.With_Realization(ID);
	}

	for ID in &ProjectionIDs {
		Realized = Realized.With_Projection(ID);
	}

	Realized.Refresh_Digest();

	Realized
}

/// Verifies the fixed point S = Realize(SystemDescriptor(S)) and builds the
/// fixed point, certificate and evidence identity.
pub fn Verify_Fixed_Point(
	SystemID: &str,
	Descriptor: &super::Descriptor::SystemDescriptor,
	Realizations: &[super::RealizationRow::Realization],
	Projections: &[crate::Projection],
	ResidualGaps: u64,
) -> (
	VerifyFixedPoint,
	super::Stability::FixedPoint,
	super::CertificateRow::Certificate,
) {
	let Realized = Realize_Descriptor(Descriptor, Realizations, Projections);

	let DescriptorDigest = super::Digest::Digest_Descriptor(Descriptor);

	let RealizedDigest = super::Digest::Digest_Descriptor(&Realized);

	let Equivalent = DescriptorDigest == RealizedDigest;

	let Unresolved_Realization =
		Realizations.iter().any(|Each| Each.Is_Unresolved());

	let Unstable_Projection = Projections
		.iter()
		.any(|Each| !super::Projection::Is_Projection_Stable(Each));

	let Stable = Equivalent
		&& !Unresolved_Realization
		&& !Unstable_Projection
		&& ResidualGaps == 0;

	let FixedPointID = format!("FixedPoint:{SystemID}");

	let CertificateID = super::CertificateRow::Certificate_ID(
		super::CertificateRow::CertificateFamily::Enum::FixedPoint,
		&FixedPointID,
	);

	let EvidenceID = super::EvidenceRow::Evidence_ID(
		super::EvidenceRow::EvidenceFamily::Enum::Digest,
		&FixedPointID,
	);

	let Certificate = super::CertificateRow::Certificate::New(
		super::CertificateRow::CertificateFamily::Enum::FixedPoint,
		&FixedPointID,
		&Descriptor.Body.ScopeID,
		&super::Digest::Digest_Text(&format!(
			"{DescriptorDigest}|{RealizedDigest}"
		)),
		Equivalent,
		"Carrier::Ontology::SelfSolution::Operation::Verify_Fixed_Point",
		vec![EvidenceID],
		if Equivalent {
			"descriptor digest equals realized descriptor digest (equation holds; stability tracked by FixedPoint.Stable and explicit residual gaps)"
		} else {
			"fixed point equation does not hold: digest mismatch"
		},
	);

	let FixedPoint = super::Stability::FixedPoint::New(
		&FixedPointID,
		SystemID,
		&Descriptor.Body.DescriptorID,
		&DescriptorDigest,
		&RealizedDigest,
		Equivalent,
		Stable,
		if Equivalent { 1 } else { 2 },
		&format!("Equivalence:FixedPoint:{SystemID}"),
		&CertificateID,
		crate::ContainerCount::New(ResidualGaps),
	);

	let Verify = VerifyFixedPoint::New(
		&format!("VerifyFixedPoint:{SystemID}"),
		SystemID,
		&Descriptor.Body.DescriptorID,
		&DescriptorDigest,
		&RealizedDigest,
		Equivalent,
		Stable,
		&FixedPointID,
		&CertificateID,
	);

	(Verify, FixedPoint, Certificate)
}
