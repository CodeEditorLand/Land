//! # Carrier::Ontology::SelfSolution::Validation: typed self-solution laws
//!
//! ## Contract
//!
//! - Every self-solution Kind hooks its body validation here: non-empty
//!   identities and references, stratified meta-level n+1 / object-level n,
//!   unique identities, digest freshness (Digest_Descriptor/Digest_Realization
//!   equality), closed relations (Equivalence only EquivalentTo/MapsTo),
//!   idempotent projections (L10), bounded fixed-point iterations, exact
//!   Passed/Total/Holds arithmetic for Parity and Conformance, certificate
//!   evidence and provenance for holding claims, positive evidence weight and
//!   positive ratio denominators.
//! - Validate_Register_Body enforces every cross reference inside the one
//!   register: descriptor to realization/projection, projection to realization,
//!   solve to descriptor, realize to projection, fixed
//!   point/verification/parity/conformance/equivalence to certificate,
//!   certificate to evidence, system to
//!   descriptor/scope/realization/projection/fixed point/ certificate/residual
//!   gap, and the residual gap count of every fixed point equals the unresolved
//!   residual gap count of the register.
//! - Validate_Exactness_Report_Body refuses an Exact report unless Covered ==
//!   Fulfilled == Required, zero Missing/Stub/FallbackOnly/residual gaps and
//!   every fixed point, parity, conformance and certificate claim holds.
//!
//! ## Limits
//!
//! - Pure validation only; no I/O, no persistence and no generation.

/// Validates one system root body.
pub fn Validate_System_Body(
	Body: &super::Root::SystemRow::Struct,
) -> Result<(), String> {
	if Body.SystemID.trim().is_empty() {
		return Err(String::from("system: SystemID must not be empty"));
	}

	if Body.Name.trim().is_empty() {
		return Err(String::from("system: Name must not be empty"));
	}

	if Body.DescriptorID.trim().is_empty() {
		return Err(String::from("system: DescriptorID must not be empty"));
	}

	if Body.ScopeID.trim().is_empty() {
		return Err(String::from("system: ScopeID must not be empty"));
	}

	if Body.MetaLevel != Body.ObjectLevel.saturating_add(1) {
		return Err(format!(
			"system: meta-level {} must equal object-level {} + 1 (stratified self-description)",
			Body.MetaLevel, Body.ObjectLevel
		));
	}

	if Body.Realizations.is_empty() {
		return Err(format!(
			"system: {} needs at least one realization",
			Body.SystemID
		));
	}

	if Body.Projections.is_empty() {
		return Err(format!(
			"system: {} needs at least one projection",
			Body.SystemID
		));
	}

	if Body.FixedPointID.trim().is_empty() {
		return Err(format!("system: {} needs a FixedPointID", Body.SystemID));
	}

	Unique(&Body.Realizations, "system realization")?;

	Unique(&Body.Projections, "system projection")?;

	Unique(&Body.CertificateIDs, "system certificate")?;

	Unique(&Body.ResidualGaps, "system residual gap")?;

	Ok(())
}

/// Validates one scope body.
pub fn Validate_Scope_Body(
	Body: &super::Scope::ScopeRow::Struct,
) -> Result<(), String> {
	if Body.ScopeID.trim().is_empty() {
		return Err(String::from("scope: ScopeID must not be empty"));
	}

	if Body.Name.trim().is_empty() {
		return Err(String::from("scope: Name must not be empty"));
	}

	if Body.MetaLevel != Body.ObjectLevel.saturating_add(1) {
		return Err(format!(
			"scope: meta-level {} must equal object-level {} + 1 (stratified exactness)",
			Body.MetaLevel, Body.ObjectLevel
		));
	}

	if Body.Required.is_empty() {
		return Err(format!(
			"scope: {} needs at least one required Container",
			Body.ScopeID
		));
	}

	let mut Seen: Vec<&str> = Vec::new();

	for Row in &Body.Required {
		if Row.ContainerID.trim().is_empty() {
			return Err(format!(
				"scope: {} has a required row without ContainerID",
				Body.ScopeID
			));
		}

		if Row.ContainerID == Body.ScopeID {
			return Err(format!(
				"scope: {} must not require itself (well-founded containment)",
				Body.ScopeID
			));
		}

		if Row.Name.trim().is_empty()
			|| Row.Kind.trim().is_empty()
			|| Row.Owner.trim().is_empty()
			|| Row.Plane.trim().is_empty()
		{
			return Err(format!(
				"scope: {} required row {} needs Name/Kind/Owner/Plane",
				Body.ScopeID, Row.ContainerID
			));
		}

		if Seen.contains(&Row.ContainerID.as_str()) {
			return Err(format!(
				"scope: {} declares required Container {} twice",
				Body.ScopeID, Row.ContainerID
			));
		}

		Seen.push(Row.ContainerID.as_str());
	}

	Ok(())
}

/// Validates one system descriptor body.
pub fn Validate_SystemDescriptor_Body(
	Body: &super::Descriptor::SystemDescriptorRow::Struct,
) -> Result<(), String> {
	if Body.DescriptorID.trim().is_empty() {
		return Err(String::from(
			"system-descriptor: DescriptorID must not be empty",
		));
	}

	if Body.Name.trim().is_empty() {
		return Err(String::from("system-descriptor: Name must not be empty"));
	}

	if Body.ScopeID.trim().is_empty() {
		return Err(String::from(
			"system-descriptor: ScopeID must not be empty",
		));
	}

	if Body.MetaLevel != Body.ObjectLevel.saturating_add(1) {
		return Err(format!(
			"system-descriptor: meta-level {} must equal object-level {} + 1",
			Body.MetaLevel, Body.ObjectLevel
		));
	}

	Body.Registry.Validate()?;

	if Body.Registry.Len() == 0 {
		return Err(format!(
			"system-descriptor: {} describes no types",
			Body.DescriptorID
		));
	}

	for Relation in &Body.Relations {
		if Relation.Source.trim().is_empty()
			|| Relation.Target.trim().is_empty()
		{
			return Err(String::from(
				"system-descriptor: relation endpoints must not be empty (L7)",
			));
		}

		if !Body.Registry.Contains(&Relation.Target) {
			return Err(format!(
				"system-descriptor: relation target {} does not resolve in the registry",
				Relation.Target
			));
		}
	}

	Unique(&Body.RealizationIDs, "system-descriptor realization")?;

	Unique(&Body.ProjectionIDs, "system-descriptor projection")?;

	if Body.Digest.trim().is_empty() {
		return Err(format!(
			"system-descriptor: {} needs a Digest",
			Body.DescriptorID
		));
	}

	Ok(())
}

/// Validates one realization body.
pub fn Validate_Realization_Body(
	Body: &super::RealizationRow::RealizationRow::Struct,
) -> Result<(), String> {
	if Body.RealizationID.trim().is_empty() {
		return Err(String::from(
			"realization: RealizationID must not be empty",
		));
	}

	if Body.Name.trim().is_empty() {
		return Err(String::from("realization: Name must not be empty"));
	}

	if Body.Owner.trim().is_empty() {
		return Err(format!(
			"realization: {} needs an Owner",
			Body.RealizationID
		));
	}

	if Body.Root.trim().is_empty() {
		return Err(format!(
			"realization: {} needs a Root",
			Body.RealizationID
		));
	}

	if Body.DescriptorID.trim().is_empty() {
		return Err(format!(
			"realization: {} needs a DescriptorID",
			Body.RealizationID
		));
	}

	Unique(&Body.Canonical, "realization canonical")?;

	Unique(&Body.ProjectionIDs, "realization projection")?;

	if Body.Digest.trim().is_empty() {
		return Err(format!(
			"realization: {} needs a Digest",
			Body.RealizationID
		));
	}

	Ok(())
}

/// Validates one solve body.
pub fn Validate_Solve_Body(
	Body: &super::Operation::SolveRow::Struct,
) -> Result<(), String> {
	if Body.SolveID.trim().is_empty() {
		return Err(String::from("solve: SolveID must not be empty"));
	}

	if Body.DescriptorID.trim().is_empty() {
		return Err(String::from("solve: DescriptorID must not be empty"));
	}

	if Body.ScopeID.trim().is_empty() {
		return Err(String::from("solve: ScopeID must not be empty"));
	}

	Unique(&Body.ProjectionIDs, "solve projection")?;

	if Body.Required.Value() != Body.ProjectionIDs.len() as u64 {
		return Err(format!(
			"solve: {} declares Required {} but plans {} projection(s)",
			Body.SolveID,
			Body.Required.Value(),
			Body.ProjectionIDs.len()
		));
	}

	if Body.Digest.trim().is_empty() {
		return Err(format!("solve: {} needs a Digest", Body.SolveID));
	}

	Ok(())
}

/// Validates one realize body.
pub fn Validate_Realize_Body(
	Body: &super::Operation::RealizeRow::Struct,
) -> Result<(), String> {
	if Body.RealizeID.trim().is_empty() {
		return Err(String::from("realize: RealizeID must not be empty"));
	}

	if Body.ProjectionID.trim().is_empty() {
		return Err(String::from("realize: ProjectionID must not be empty"));
	}

	if Body.RealizationID.trim().is_empty() {
		return Err(String::from("realize: RealizationID must not be empty"));
	}

	if Body.Target.trim().is_empty() {
		return Err(format!("realize: {} needs a Target", Body.RealizeID));
	}

	if Body.Digest.trim().is_empty() {
		return Err(format!("realize: {} needs a Digest", Body.RealizeID));
	}

	if !Body.Idempotent {
		return Err(format!(
			"realize: {} must be idempotent (L10 projection functoriality)",
			Body.RealizeID
		));
	}

	Ok(())
}

/// Validates one fixed-point verification body.
pub fn Validate_VerifyFixedPoint_Body(
	Body: &super::Operation::VerifyFixedPointRow::Struct,
) -> Result<(), String> {
	if Body.VerifyID.trim().is_empty() {
		return Err(String::from(
			"verify-fixed-point: VerifyID must not be empty",
		));
	}

	if Body.SystemID.trim().is_empty() {
		return Err(String::from(
			"verify-fixed-point: SystemID must not be empty",
		));
	}

	if Body.DescriptorID.trim().is_empty() {
		return Err(String::from(
			"verify-fixed-point: DescriptorID must not be empty",
		));
	}

	if Body.DescriptorDigest.trim().is_empty()
		|| Body.RealizedDigest.trim().is_empty()
	{
		return Err(format!(
			"verify-fixed-point: {} needs both digests",
			Body.VerifyID
		));
	}

	if Body.Equivalent && Body.DescriptorDigest != Body.RealizedDigest {
		return Err(format!(
			"verify-fixed-point: {} claims Equivalent with differing digests",
			Body.VerifyID
		));
	}

	if Body.Holds && !Body.Equivalent {
		return Err(format!(
			"verify-fixed-point: {} cannot hold without Equivalent",
			Body.VerifyID
		));
	}

	if Body.FixedPointID.trim().is_empty()
		|| Body.CertificateID.trim().is_empty()
	{
		return Err(format!(
			"verify-fixed-point: {} needs FixedPointID and CertificateID",
			Body.VerifyID
		));
	}

	Ok(())
}

/// Validates one fixed point body.
pub fn Validate_FixedPoint_Body(
	Body: &super::Stability::FixedPointRow::Struct,
) -> Result<(), String> {
	if Body.FixedPointID.trim().is_empty() {
		return Err(String::from(
			"fixed-point: FixedPointID must not be empty",
		));
	}

	if Body.SystemID.trim().is_empty() {
		return Err(String::from("fixed-point: SystemID must not be empty"));
	}

	if Body.DescriptorID.trim().is_empty() {
		return Err(String::from(
			"fixed-point: DescriptorID must not be empty",
		));
	}

	if Body.DescriptorDigest.trim().is_empty()
		|| Body.RealizedDigest.trim().is_empty()
	{
		return Err(format!(
			"fixed-point: {} needs both digests",
			Body.FixedPointID
		));
	}

	if Body.Equivalent && Body.DescriptorDigest != Body.RealizedDigest {
		return Err(format!(
			"fixed-point: {} claims Equivalent with differing digests",
			Body.FixedPointID
		));
	}

	if Body.Stable && !Body.Equivalent {
		return Err(format!(
			"fixed-point: {} cannot be Stable without Equivalent",
			Body.FixedPointID
		));
	}

	if Body.Stable && Body.ResidualGaps.Value() > 0 {
		return Err(format!(
			"fixed-point: {} cannot be Stable with {} residual gap(s)",
			Body.FixedPointID,
			Body.ResidualGaps.Value()
		));
	}

	if Body.Iterations == 0 || Body.Iterations > 2 {
		return Err(format!(
			"fixed-point: {} Iterations {} outside bounded 1..=2",
			Body.FixedPointID, Body.Iterations
		));
	}

	if Body.EquivalenceID.trim().is_empty()
		|| Body.CertificateID.trim().is_empty()
	{
		return Err(format!(
			"fixed-point: {} needs EquivalenceID and CertificateID",
			Body.FixedPointID
		));
	}

	Ok(())
}

/// Validates one equivalence body.
pub fn Validate_Equivalence_Body(
	Body: &super::EquivalenceRow::EquivalenceRow::Struct,
) -> Result<(), String> {
	if Body.EquivalenceID.trim().is_empty() {
		return Err(String::from(
			"equivalence: EquivalenceID must not be empty",
		));
	}

	if Body.Left.trim().is_empty() || Body.Right.trim().is_empty() {
		return Err(format!(
			"equivalence: {} needs both Left and Right identities (L7)",
			Body.EquivalenceID
		));
	}

	if Body.Left == Body.Right {
		return Err(format!(
			"equivalence: {} must relate two distinct identities",
			Body.EquivalenceID
		));
	}

	if !super::EquivalenceRow::Equivalence::Is_Equivalence_Relation(
		Body.Relation,
	) {
		return Err(format!(
			"equivalence: {} relation {} is not EquivalentTo or MapsTo",
			Body.EquivalenceID,
			Body.Relation.As_Str()
		));
	}

	if Body.ScopeID.trim().is_empty() {
		return Err(format!(
			"equivalence: {} needs a ScopeID",
			Body.EquivalenceID
		));
	}

	if Body.Holds && Body.Witness.trim().is_empty() {
		return Err(format!(
			"equivalence: {} cannot hold without a Witness",
			Body.EquivalenceID
		));
	}

	Ok(())
}

/// Validates one parity body: derived obligation arithmetic and certificate
/// requirement.
pub fn Validate_Parity_Body(
	Body: &super::ParityRow::ParityRow::Struct,
) -> Result<(), String> {
	if Body.ParityID.trim().is_empty() {
		return Err(String::from("parity: ParityID must not be empty"));
	}

	if Body.LeftRealization.trim().is_empty()
		|| Body.RightRealization.trim().is_empty()
	{
		return Err(format!(
			"parity: {} needs both realization identities",
			Body.ParityID
		));
	}

	if Body.LeftRealization == Body.RightRealization {
		return Err(format!(
			"parity: {} must relate two distinct realizations",
			Body.ParityID
		));
	}

	if Body.ScopeID.trim().is_empty() {
		return Err(format!("parity: {} needs a ScopeID", Body.ParityID));
	}

	if Body.Obligations.is_empty() {
		return Err(format!(
			"parity: {} has no obligations (no vacuous parity)",
			Body.ParityID
		));
	}

	let mut Seen: Vec<&str> = Vec::new();

	for Obligation in &Body.Obligations {
		if Obligation.ObligationID.trim().is_empty()
			|| Obligation.Canonical.trim().is_empty()
			|| Obligation.Left.trim().is_empty()
			|| Obligation.Right.trim().is_empty()
		{
			return Err(format!(
				"parity: {} has an obligation without identity/canonical/endpoints",
				Body.ParityID
			));
		}

		if Seen.contains(&Obligation.ObligationID.as_str()) {
			return Err(format!(
				"parity: {} declares obligation {} twice",
				Body.ParityID, Obligation.ObligationID
			));
		}

		Seen.push(Obligation.ObligationID.as_str());
	}

	let Total =
		Body.Obligations.iter().filter(|Each| Each.Required).count() as u64;

	let Passed = Body
		.Obligations
		.iter()
		.filter(|Each| Each.Required && Each.Holds)
		.count() as u64;

	if Body.Total.Value() != Total || Body.Passed.Value() != Passed {
		return Err(format!(
			"parity: {} Passed/Total {}/{} do not match obligations {}/{}",
			Body.ParityID,
			Body.Passed.Value(),
			Body.Total.Value(),
			Passed,
			Total
		));
	}

	if Body.Holds != (Total > 0 && Passed == Total) {
		return Err(format!(
			"parity: {} Holds {} does not match obligation arithmetic",
			Body.ParityID, Body.Holds
		));
	}

	if Body.Holds && Body.CertificateID.trim().is_empty() {
		return Err(format!(
			"parity: {} cannot hold without a CertificateID",
			Body.ParityID
		));
	}

	Ok(())
}

/// Validates one conformance body: check arithmetic and certificate
/// requirement.
pub fn Validate_Conformance_Body(
	Body: &super::ConformanceRow::ConformanceRow::Struct,
) -> Result<(), String> {
	if Body.ConformanceID.trim().is_empty() {
		return Err(String::from(
			"conformance: ConformanceID must not be empty",
		));
	}

	if Body.RealizationID.trim().is_empty()
		|| Body.DescriptorID.trim().is_empty()
		|| Body.ScopeID.trim().is_empty()
	{
		return Err(format!(
			"conformance: {} needs RealizationID, DescriptorID and ScopeID",
			Body.ConformanceID
		));
	}

	if Body.Checks.is_empty() {
		return Err(format!(
			"conformance: {} has no checks (no vacuous conformance)",
			Body.ConformanceID
		));
	}

	let mut Seen: Vec<&str> = Vec::new();

	for Check in &Body.Checks {
		if Check.CheckID.trim().is_empty() {
			return Err(format!(
				"conformance: {} has a check without CheckID",
				Body.ConformanceID
			));
		}

		if Seen.contains(&Check.CheckID.as_str()) {
			return Err(format!(
				"conformance: {} declares check {} twice",
				Body.ConformanceID, Check.CheckID
			));
		}

		Seen.push(Check.CheckID.as_str());
	}

	let Total = Body.Checks.iter().filter(|Each| Each.Required).count() as u64;

	let Passed =
		Body.Checks.iter().filter(|Each| Each.Required && Each.Holds).count()
			as u64;

	if Body.Total.Value() != Total || Body.Passed.Value() != Passed {
		return Err(format!(
			"conformance: {} Passed/Total {}/{} do not match checks {}/{}",
			Body.ConformanceID,
			Body.Passed.Value(),
			Body.Total.Value(),
			Passed,
			Total
		));
	}

	if Body.Holds != (Total > 0 && Passed == Total) {
		return Err(format!(
			"conformance: {} Holds {} does not match check arithmetic",
			Body.ConformanceID, Body.Holds
		));
	}

	if Body.Holds && Body.CertificateID.trim().is_empty() {
		return Err(format!(
			"conformance: {} cannot hold without a CertificateID",
			Body.ConformanceID
		));
	}

	Ok(())
}

/// Validates one certificate body.
pub fn Validate_Certificate_Body(
	Body: &super::CertificateRow::CertificateRow::Struct,
) -> Result<(), String> {
	if Body.CertificateID.trim().is_empty() {
		return Err(String::from(
			"certificate: CertificateID must not be empty",
		));
	}

	if Body.Subject.trim().is_empty() {
		return Err(format!(
			"certificate: {} needs a Subject",
			Body.CertificateID
		));
	}

	if Body.ScopeID.trim().is_empty() {
		return Err(format!(
			"certificate: {} needs a ScopeID",
			Body.CertificateID
		));
	}

	if Body.Digest.trim().is_empty() {
		return Err(format!(
			"certificate: {} needs a Digest",
			Body.CertificateID
		));
	}

	if Body.Issuer.trim().is_empty() {
		return Err(format!(
			"certificate: {} needs an Issuer",
			Body.CertificateID
		));
	}

	if Body.Holds && Body.Evidence.is_empty() {
		return Err(format!(
			"certificate: {} cannot hold without Evidence",
			Body.CertificateID
		));
	}

	if Body.Holds && Body.Provenance.trim().is_empty() {
		return Err(format!(
			"certificate: {} cannot hold without Provenance",
			Body.CertificateID
		));
	}

	Unique(&Body.Evidence, "certificate evidence")?;

	Ok(())
}

/// Validates one evidence body.
pub fn Validate_Evidence_Body(
	Body: &super::EvidenceRow::EvidenceRow::Struct,
) -> Result<(), String> {
	if Body.EvidenceID.trim().is_empty() {
		return Err(String::from("evidence: EvidenceID must not be empty"));
	}

	if Body.Subject.trim().is_empty() {
		return Err(format!("evidence: {} needs a Subject", Body.EvidenceID));
	}

	if Body.Reference.trim().is_empty() {
		return Err(format!("evidence: {} needs a Reference", Body.EvidenceID));
	}

	if Body.Digest.trim().is_empty() {
		return Err(format!("evidence: {} needs a Digest", Body.EvidenceID));
	}

	if Body.Weight.Value() == 0 {
		return Err(format!(
			"evidence: {} needs a positive ContainerWeight",
			Body.EvidenceID
		));
	}

	Ok(())
}

/// Validates one exactness report body.
pub fn Validate_Exactness_Report_Body(
	Body: &super::Report::ExactnessReportRow::Struct,
) -> Result<(), String> {
	if Body.ReportID.trim().is_empty()
		|| Body.SystemID.trim().is_empty()
		|| Body.ScopeID.trim().is_empty()
	{
		return Err(String::from(
			"exactness-report: ReportID, SystemID and ScopeID must not be empty",
		));
	}

	if Body.Required.Value() == 0 {
		return Err(String::from(
			"exactness-report: required count must be positive (no vacuous exactness)",
		));
	}

	if Body.Covered.Value() > Body.Required.Value()
		|| Body.Fulfilled.Value() > Body.Required.Value()
	{
		return Err(String::from(
			"exactness-report: covered/fulfilled must not exceed required",
		));
	}

	if Body.Exact {
		if Body.Covered.Value() != Body.Required.Value()
			|| Body.Fulfilled.Value() != Body.Required.Value()
		{
			return Err(String::from(
				"exactness-report: Exact requires Covered == Fulfilled == Required",
			));
		}

		if Body.Missing.Value() > 0
			|| Body.Stub.Value() > 0
			|| Body.FallbackOnly.Value() > 0
			|| Body.ResidualGaps.Value() > 0
		{
			return Err(String::from(
				"exactness-report: Exact requires zero Missing/Stub/FallbackOnly/residual gaps",
			));
		}

		if !Body.FixedPointHolds
			|| !Body.ParityHolds
			|| !Body.ConformanceHolds
			|| !Body.CertificateHolds
		{
			return Err(String::from(
				"exactness-report: Exact requires FixedPointHolds, ParityHolds, ConformanceHolds and CertificateHolds",
			));
		}
	}

	Ok(())
}

/// Validates the full self-solution register: every row and every cross
/// reference.
pub fn Validate_Register_Body(
	Body: &super::Register::SelfSolutionRegisterRow::Struct,
) -> Result<(), String> {
	if Body.RegisterID.trim().is_empty() {
		return Err(String::from(
			"self-solution-register: RegisterID must not be empty",
		));
	}

	if Body.SystemID.trim().is_empty()
		|| Body.DescriptorID.trim().is_empty()
		|| Body.ScopeID.trim().is_empty()
	{
		return Err(String::from(
			"self-solution-register: SystemID, DescriptorID and ScopeID must not be empty",
		));
	}

	for Row in Body.Scopes.values() {
		Row.Validate()?;
	}

	for Row in Body.Systems.values() {
		Row.Validate()?;
	}

	for Row in Body.Descriptors.values() {
		Row.Validate()?;

		if !Row.Digest_Holds() {
			return Err(format!(
				"self-solution-register: descriptor {} digest is stale",
				Row.Id()
			));
		}

		for ID in &Row.Body.RealizationIDs {
			if !Body.Realizations.contains_key(ID) {
				return Err(format!(
					"self-solution-register: descriptor {} realization {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}

		for ID in &Row.Body.ProjectionIDs {
			if !Body.Projections.contains_key(ID) {
				return Err(format!(
					"self-solution-register: descriptor {} projection {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}
	}

	for Row in Body.Realizations.values() {
		Row.Validate()?;

		if !Row.Digest_Holds() {
			return Err(format!(
				"self-solution-register: realization {} digest is stale",
				Row.Id()
			));
		}

		for ID in &Row.Body.ProjectionIDs {
			if !Body.Projections.contains_key(ID) {
				return Err(format!(
					"self-solution-register: realization {} projection {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}
	}

	for Row in Body.Projections.values() {
		Row.Validate()?;

		if !Body.Realizations.contains_key(&Row.Body.Realization) {
			return Err(format!(
				"self-solution-register: projection {} realization {} does not resolve",
				Row.Id(),
				Row.Body.Realization
			));
		}
	}

	for Row in Body.Solves.values() {
		Row.Validate()?;

		if !Body.Descriptors.contains_key(&Row.Body.DescriptorID) {
			return Err(format!(
				"self-solution-register: solve {} descriptor {} does not resolve",
				Row.Id(),
				Row.Body.DescriptorID
			));
		}
	}

	for Row in Body.Realizes.values() {
		Row.Validate()?;

		if !Body.Projections.contains_key(&Row.Body.ProjectionID) {
			return Err(format!(
				"self-solution-register: realize {} projection {} does not resolve",
				Row.Id(),
				Row.Body.ProjectionID
			));
		}
	}

	for Row in Body.FixedPoints.values() {
		Row.Validate()?;

		if !Body.Certificates.contains_key(&Row.Body.CertificateID) {
			return Err(format!(
				"self-solution-register: fixed point {} certificate {} does not resolve",
				Row.Id(),
				Row.Body.CertificateID
			));
		}
	}

	for Row in Body.VerifyFixedPoints.values() {
		Row.Validate()?;

		if !Body.FixedPoints.contains_key(&Row.Body.FixedPointID) {
			return Err(format!(
				"self-solution-register: verify {} fixed point {} does not resolve",
				Row.Id(),
				Row.Body.FixedPointID
			));
		}

		if !Body.Certificates.contains_key(&Row.Body.CertificateID) {
			return Err(format!(
				"self-solution-register: verify {} certificate {} does not resolve",
				Row.Id(),
				Row.Body.CertificateID
			));
		}
	}

	for Row in Body.Equivalences.values() {
		Row.Validate()?;

		if !Row.Body.CertificateID.is_empty()
			&& !Body.Certificates.contains_key(&Row.Body.CertificateID)
		{
			return Err(format!(
				"self-solution-register: equivalence {} certificate {} does not resolve",
				Row.Id(),
				Row.Body.CertificateID
			));
		}
	}

	for Row in Body.Parities.values() {
		Row.Validate()?;

		if !Body.Realizations.contains_key(&Row.Body.LeftRealization) {
			return Err(format!(
				"self-solution-register: parity {} left realization {} does not resolve",
				Row.Id(),
				Row.Body.LeftRealization
			));
		}

		if !Body.Realizations.contains_key(&Row.Body.RightRealization) {
			return Err(format!(
				"self-solution-register: parity {} right realization {} does not resolve",
				Row.Id(),
				Row.Body.RightRealization
			));
		}

		if !Body.Certificates.contains_key(&Row.Body.CertificateID) {
			return Err(format!(
				"self-solution-register: parity {} certificate {} does not resolve",
				Row.Id(),
				Row.Body.CertificateID
			));
		}
	}

	for Row in Body.Conformances.values() {
		Row.Validate()?;

		if !Body.Realizations.contains_key(&Row.Body.RealizationID) {
			return Err(format!(
				"self-solution-register: conformance {} realization {} does not resolve",
				Row.Id(),
				Row.Body.RealizationID
			));
		}

		if !Body.Descriptors.contains_key(&Row.Body.DescriptorID) {
			return Err(format!(
				"self-solution-register: conformance {} descriptor {} does not resolve",
				Row.Id(),
				Row.Body.DescriptorID
			));
		}

		if !Body.Certificates.contains_key(&Row.Body.CertificateID) {
			return Err(format!(
				"self-solution-register: conformance {} certificate {} does not resolve",
				Row.Id(),
				Row.Body.CertificateID
			));
		}
	}

	for Row in Body.Certificates.values() {
		Row.Validate()?;

		for ID in &Row.Body.Evidence {
			if !Body.Evidences.contains_key(ID) {
				return Err(format!(
					"self-solution-register: certificate {} evidence {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}
	}

	for Row in Body.Evidences.values() {
		Row.Validate()?;
	}

	for Row in &Body.ResidualGaps {
		Row.Validate()?;
	}

	let Unresolved =
		Body.ResidualGaps.iter().filter(|Each| Each.Is_Unresolved()).count()
			as u64;

	for Row in Body.FixedPoints.values() {
		if Row.Body.SystemID == Body.SystemID
			&& Row.Body.ResidualGaps.Value() != Unresolved
		{
			return Err(format!(
				"self-solution-register: fixed point {} declares {} residual gap(s) but the register holds {}",
				Row.Id(),
				Row.Body.ResidualGaps.Value(),
				Unresolved
			));
		}
	}

	if !Body.Systems.contains_key(&Body.SystemID) {
		return Err(format!(
			"self-solution-register: system {} does not resolve",
			Body.SystemID
		));
	}

	if !Body.Descriptors.contains_key(&Body.DescriptorID) {
		return Err(format!(
			"self-solution-register: descriptor {} does not resolve",
			Body.DescriptorID
		));
	}

	if !Body.Scopes.contains_key(&Body.ScopeID) {
		return Err(format!(
			"self-solution-register: scope {} does not resolve",
			Body.ScopeID
		));
	}

	for Row in Body.Systems.values() {
		if !Body.Descriptors.contains_key(&Row.Body.DescriptorID) {
			return Err(format!(
				"self-solution-register: system {} descriptor {} does not resolve",
				Row.Id(),
				Row.Body.DescriptorID
			));
		}

		if !Body.Scopes.contains_key(&Row.Body.ScopeID) {
			return Err(format!(
				"self-solution-register: system {} scope {} does not resolve",
				Row.Id(),
				Row.Body.ScopeID
			));
		}

		for ID in &Row.Body.Realizations {
			if !Body.Realizations.contains_key(ID) {
				return Err(format!(
					"self-solution-register: system {} realization {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}

		for ID in &Row.Body.Projections {
			if !Body.Projections.contains_key(ID) {
				return Err(format!(
					"self-solution-register: system {} projection {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}

		if !Row.Body.FixedPointID.is_empty()
			&& !Body.FixedPoints.contains_key(&Row.Body.FixedPointID)
		{
			return Err(format!(
				"self-solution-register: system {} fixed point {} does not resolve",
				Row.Id(),
				Row.Body.FixedPointID
			));
		}

		for ID in &Row.Body.CertificateIDs {
			if !Body.Certificates.contains_key(ID) {
				return Err(format!(
					"self-solution-register: system {} certificate {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}

		for ID in &Row.Body.ResidualGaps {
			if !Body.ResidualGaps.iter().any(|Each| Each.Id() == ID.as_str()) {
				return Err(format!(
					"self-solution-register: system {} residual gap {} does not resolve",
					Row.Id(),
					ID
				));
			}
		}
	}

	Ok(())
}

/// Refuses duplicate non-empty identity labels.
fn Unique(Values: &[String], Label: &str) -> Result<(), String> {
	let mut Seen: Vec<&str> = Vec::new();

	for Value in Values {
		if Seen.contains(&Value.as_str()) {
			return Err(format!("self-solution: duplicate {Label} {Value}"));
		}

		Seen.push(Value.as_str());
	}

	Ok(())
}
