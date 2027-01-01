//! # Carrier::Ontology::SelfSolution::Stability: FixedPoint row and predicates
//!
//! ## Contract
//!
//! - FixedPoint = Container<FixedPointKind> is the fixed point S =
//!   Realize(SystemDescriptor(S)) up to typed equivalence: FixedPointID,
//!   SystemID, DescriptorID, DescriptorDigest, RealizedDigest, Equivalent,
//!   Stable, Iterations, EquivalenceID, CertificateID, ResidualGaps
//!   (ContainerCount) and Status.
//! - Equivalent means the two canonical digests are equal; Stable means
//!   Equivalent plus no unresolved realization/projection and zero residual
//!   gaps. Holds() is Stable && Equivalent && ResidualGaps == 0. A deferred
//!   verification gap therefore refuses Holds() honestly.
//! - Iterations is bounded (1 when already equivalent, 2 when the digest must
//!   converge again).
//!
//! ## Limits
//!
//! - Fixed point row only; verification logic lives in
//!   Operation::Verify_Fixed_Point.

/// Typed body row of one FixedPoint Container.
pub mod FixedPointRow {
	/// One fixed point row.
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
		/// Stable fixed point identity.
		pub FixedPointID: String,

		/// System identity owning this fixed point.
		pub SystemID: String,

		/// Descriptor identity compared with its realization.
		pub DescriptorID: String,

		/// Canonical digest of the declared descriptor.
		pub DescriptorDigest: String,

		/// Canonical digest of the realized descriptor.
		pub RealizedDigest: String,

		/// Whether both digests are equal.
		pub Equivalent: bool,

		/// Whether the fixed point is stable (equivalent, resolved and
		/// gap-free).
		pub Stable: bool,

		/// Bounded convergence iterations.
		pub Iterations: u32,

		/// Equivalence identity witnessing the fixed point.
		pub EquivalenceID: String,

		/// Certificate identity proving the fixed point.
		pub CertificateID: String,

		/// Residual gap Placeholder count in Container units.
		pub ResidualGaps: crate::ContainerCount,

		/// Canonical lifecycle status.
		pub Status: crate::NoticeStatus::Enum,
	}
}

crate::Define_Container_Kind!(
	FixedPointKind,
	"FixedPoint",
	FixedPointRow::Struct,
	super::Validation::Validate_FixedPoint_Body
);

/// Canonical fixed point row: FixedPoint = Container<FixedPointKind>.
pub type FixedPoint = crate::Container<FixedPointKind>;

impl FixedPoint {
	/// Builds one fixed point row.
	#[allow(clippy::too_many_arguments)]
	pub fn New(
		FixedPointID: &str,
		SystemID: &str,
		DescriptorID: &str,
		DescriptorDigest: &str,
		RealizedDigest: &str,
		Equivalent: bool,
		Stable: bool,
		Iterations: u32,
		EquivalenceID: &str,
		CertificateID: &str,
		ResidualGaps: crate::ContainerCount,
	) -> Self {
		Self::From_Body(
			FixedPointID.to_string(),
			FixedPointRow::Struct {
				FixedPointID: FixedPointID.to_string(),
				SystemID: SystemID.to_string(),
				DescriptorID: DescriptorID.to_string(),
				DescriptorDigest: DescriptorDigest.to_string(),
				RealizedDigest: RealizedDigest.to_string(),
				Equivalent,
				Stable,
				Iterations,
				EquivalenceID: EquivalenceID.to_string(),
				CertificateID: CertificateID.to_string(),
				ResidualGaps,
				Status: crate::NoticeStatus::Enum::Described,
			},
		)
	}

	/// Whether the fixed point holds: stable, equivalent and gap-free.
	pub fn Holds(&self) -> bool {
		self.Body.Stable
			&& self.Body.Equivalent
			&& self.Body.ResidualGaps.Value() == 0
	}

	/// Whether both canonical digests are equal.
	pub fn Digest_Equal(&self) -> bool {
		!self.Body.DescriptorDigest.is_empty()
			&& self.Body.DescriptorDigest == self.Body.RealizedDigest
	}
}
