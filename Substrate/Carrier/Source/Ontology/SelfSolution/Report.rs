//! # Carrier::Ontology::SelfSolution::Report: exactness report and Check_Exactness
//!
//! ## Contract
//!
//! - ExactnessReport = Container<ExactnessReportKind> carries ReportID,
//!   SystemID, ScopeID,
//!   Required/Covered/Fulfilled/Missing/Stub/FallbackOnly/ResidualGaps
//!   ContainerCount values, the canonical Coverage/Fulfillment/Progress/Impact
//!   measurement rows, FixedPointHolds, ParityHolds, ConformanceHolds,
//!   CertificateHolds and Exact.
//! - Check_Exactness measures one scope in the register: Coverage =
//!   covered/required (covered is not Missing/Stub/FallbackOnly/Disabled),
//!   Fulfillment = verified/required, Progress = verified/required, Impact =
//!   missing-covered/required. Exact holds only when Required > 0, Covered ==
//!   Fulfilled == Required, zero Missing/Stub/FallbackOnly, zero unresolved
//!   residual gaps, the fixed point holds and every parity, conformance and
//!   certificate holds.
//! - A scope with zero required Containers is refused (no vacuous exactness).
//!
//! ## Limits
//!
//! - Pure measurement over register rows; gate/validator wiring stays with
//!   Maintain.

/// Typed body row of one ExactnessReport Container.
pub mod ExactnessReportRow {
	/// One exactness report row.
	#[derive(Debug, Clone, PartialEq, Eq, Default)]
	pub struct Struct {
		/// Stable report identity.
		pub ReportID: String,

		/// System identity measured.
		pub SystemID: String,

		/// Scope identity measured.
		pub ScopeID: String,

		/// Required Container count.
		pub Required: crate::ContainerCount,

		/// Covered Container count.
		pub Covered: crate::ContainerCount,

		/// Fulfilled Container count.
		pub Fulfilled: crate::ContainerCount,

		/// Missing Container count.
		pub Missing: crate::ContainerCount,

		/// Stub Container count.
		pub Stub: crate::ContainerCount,

		/// FallbackOnly Container count.
		pub FallbackOnly: crate::ContainerCount,

		/// Unresolved residual gap count.
		pub ResidualGaps: crate::ContainerCount,

		/// Canonical ContainerCoverage measurement row.
		pub Coverage: Option<crate::ContainerCoverage>,

		/// Canonical ContainerFulfillment measurement row.
		pub Fulfillment: Option<crate::ContainerFulfillment>,

		/// Canonical ContainerProgress measurement row.
		pub Progress: Option<crate::ContainerProgress>,

		/// Canonical ContainerImpact measurement row.
		pub Impact: Option<crate::ContainerImpact>,

		/// Whether the fixed point holds.
		pub FixedPointHolds: bool,

		/// Whether every parity holds.
		pub ParityHolds: bool,

		/// Whether every conformance holds.
		pub ConformanceHolds: bool,

		/// Whether every certificate holds with evidence.
		pub CertificateHolds: bool,

		/// Whether the scope is an exact solution of itself.
		pub Exact: bool,
	}
}

crate::Define_Container_Kind!(
	ExactnessReportKind,
	"ExactnessReport",
	ExactnessReportRow::Struct,
	super::Validation::Validate_Exactness_Report_Body
);

/// Canonical exactness report row: ExactnessReport =
/// Container<ExactnessReportKind>.
pub type ExactnessReport = crate::Container<ExactnessReportKind>;

impl ExactnessReport {
	/// Whether the measured scope is an exact solution of itself.
	pub fn Is_Exact(&self) -> bool { self.Body.Exact }

	/// Coverage ratio of the measured scope (0.0 when absent).
	pub fn Coverage_Ratio(&self) -> f64 {
		self.Body
			.Coverage
			.as_ref()
			.map(|Each| Each.Body.Ratio.Ratio())
			.unwrap_or(0.0)
	}

	/// Fulfillment ratio of the measured scope (0.0 when absent).
	pub fn Fulfillment_Ratio(&self) -> f64 {
		self.Body
			.Fulfillment
			.as_ref()
			.map(|Each| Each.Body.Ratio.Ratio())
			.unwrap_or(0.0)
	}
}

/// Measures one scope in the self-solution register and returns the exactness
/// report.
pub fn Check_Exactness(
	Register: &super::Register::SelfSolutionRegister,

	ScopeID: &str,
) -> Result<ExactnessReport, String> {
	let Scope = Register.Scope_Of(ScopeID).ok_or_else(|| {
		format!("self-solution: scope {ScopeID} does not resolve")
	})?;

	let Required = Scope.Required_Count();

	if Required.Value() == 0 {
		return Err(format!(
			"self-solution: scope {ScopeID} has no required Containers"
		));
	}

	let Covered = Scope.Covered_Count();

	let Fulfilled = Scope.Fulfilled_Count();

	let mut Missing = 0u64;

	let mut Stub = 0u64;

	let mut FallbackOnly = 0u64;

	for Row in &Scope.Body.Required {
		if !Row.Required {
			continue;
		}

		match Row.Status {
			crate::NoticeStatus::Enum::Missing => Missing += 1,

			crate::NoticeStatus::Enum::Stub => Stub += 1,

			crate::NoticeStatus::Enum::FallbackOnly => FallbackOnly += 1,

			_ => {},
		}
	}

	let Residual = Register.Unresolved_Residual_Gap_Count();

	let FixedPointHolds =
		Register.Body.FixedPoints.values().any(|Each| Each.Holds());

	let ParityHolds = !Register.Body.Parities.is_empty()
		&& Register.Body.Parities.values().all(|Each| Each.Body.Holds);

	let ConformanceHolds = !Register.Body.Conformances.is_empty()
		&& Register.Body.Conformances.values().all(|Each| Each.Body.Holds);

	let CertificateHolds = Certificate_Claims_Hold(Register);

	let Exact = Required.Value() == Covered.Value()
		&& Required.Value() == Fulfilled.Value()
		&& Missing == 0
		&& Stub == 0
		&& FallbackOnly == 0
		&& Residual == 0
		&& FixedPointHolds
		&& ParityHolds
		&& ConformanceHolds
		&& CertificateHolds;

	let Coverage = crate::New_Coverage(
		&format!("Exactness:Coverage:{ScopeID}"),
		Covered,
		Required,
	)
	.map_err(|Why| Why.to_string())?;

	let Fulfillment = crate::New_Fulfillment(
		&format!("Exactness:Fulfillment:{ScopeID}"),
		Fulfilled,
		Required,
	)
	.map_err(|Why| Why.to_string())?;

	let Progress = crate::New_Progress(
		&format!("Exactness:Progress:{ScopeID}"),
		Fulfilled,
		Required,
	)
	.map_err(|Why| Why.to_string())?;

	let Affected = Required.Saturating_Sub(Covered);

	let Impact = crate::New_Impact(
		&format!("Exactness:Impact:{ScopeID}"),
		Affected,
		Required,
	)
	.map_err(|Why| Why.to_string())?;

	let ID = format!("ExactnessReport:{ScopeID}");

	Ok(ExactnessReport::From_Body(
		ID.clone(),
		ExactnessReportRow::Struct {
			ReportID: ID,
			SystemID: Register.Body.SystemID.clone(),
			ScopeID: ScopeID.to_string(),
			Required,
			Covered,
			Fulfilled,
			Missing: crate::ContainerCount::New(Missing),
			Stub: crate::ContainerCount::New(Stub),
			FallbackOnly: crate::ContainerCount::New(FallbackOnly),
			ResidualGaps: crate::ContainerCount::New(Residual),
			Coverage: Some(Coverage),
			Fulfillment: Some(Fulfillment),
			Progress: Some(Progress),
			Impact: Some(Impact),
			FixedPointHolds,
			ParityHolds,
			ConformanceHolds,
			CertificateHolds,
			Exact,
		},
	))
}

/// Whether every certificate holds with evidence and every referenced
/// certificate resolves and holds.
pub fn Certificate_Claims_Hold(
	Register: &super::Register::SelfSolutionRegister,
) -> bool {
	if Register.Body.Certificates.is_empty() {
		return false;
	}

	if !Register
		.Body
		.Certificates
		.values()
		.all(|Each| Each.Body.Holds && Each.Holds_With_Evidence())
	{
		return false;
	}

	for Row in Register.Body.FixedPoints.values() {
		if !Register
			.Certificate_Of(&Row.Body.CertificateID)
			.map(|Each| Each.Body.Holds)
			.unwrap_or(false)
		{
			return false;
		}
	}

	for Row in Register.Body.VerifyFixedPoints.values() {
		if !Register
			.Certificate_Of(&Row.Body.CertificateID)
			.map(|Each| Each.Body.Holds)
			.unwrap_or(false)
		{
			return false;
		}
	}

	for Row in Register.Body.Parities.values() {
		if Row.Body.Holds
			&& !Register
				.Certificate_Of(&Row.Body.CertificateID)
				.map(|Each| Each.Body.Holds)
				.unwrap_or(false)
		{
			return false;
		}
	}

	for Row in Register.Body.Conformances.values() {
		if Row.Body.Holds
			&& !Register
				.Certificate_Of(&Row.Body.CertificateID)
				.map(|Each| Each.Body.Holds)
				.unwrap_or(false)
		{
			return false;
		}
	}

	for Row in Register.Body.Equivalences.values() {
		if Row.Body.Holds
			&& !Register
				.Certificate_Of(&Row.Body.CertificateID)
				.map(|Each| Each.Body.Holds)
				.unwrap_or(false)
		{
			return false;
		}
	}

	true
}
