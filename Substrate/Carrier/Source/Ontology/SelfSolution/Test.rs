//! # Carrier::Ontology::SelfSolution::Test: fixed point, parity, conformance and exactness checks for the self-solution owner
//!
//! Behavior tests for the self-solution owner (fixed point, parity,
//! conformance, exactness).
use super::*;

#[test]
fn Canonical_Register_Is_Stratified_Digest_Keyed_And_Verification_Pending() {
	let Register = Canonical_Register();

	assert!(Register.Validate().is_ok());

	let Scope = Register.Scope_Of("Scope:Land").unwrap();

	assert!(Scope.Stratified());

	assert!(Scope.Is_Exact_Scope());

	let Descriptor = Register.Descriptor_Of("SystemDescriptor:Land").unwrap();

	assert!(Descriptor.Stratified());

	assert!(Descriptor.Digest_Holds());

	assert!(Descriptor.Type_Count() >= 17);

	let Fixed = Register.Body.FixedPoints.values().next().unwrap();

	assert!(Fixed.Body.Equivalent);

	assert!(Fixed.Digest_Equal());

	assert!(!Fixed.Body.Stable);

	assert!(!Fixed.Holds());

	let Report = Check_Exactness(&Register, "Scope:Land").unwrap();

	assert!(Report.Validate().is_ok());

	assert_eq!(Report.Body.Required.Value(), 65);

	assert_eq!(Report.Body.Covered.Value(), 65);

	assert_eq!(Report.Body.Fulfilled.Value(), 0);

	assert_eq!(Report.Body.ResidualGaps.Value(), 1);

	assert!(!Report.Is_Exact());

	assert_eq!(Report.Coverage_Ratio(), 1.0);

	assert_eq!(Report.Fulfillment_Ratio(), 0.0);

	let Parity = Register.Body.Parities.values().next().unwrap();

	assert!(Parity.Body.Holds);

	assert_eq!(Parity.Body.Total.Value(), 10);

	assert_eq!(Parity.Body.Passed.Value(), 10);

	assert!(Parity.Obligation_Coverage().is_ok());

	assert_eq!(Register.Body.Conformances.len(), 6);

	assert!(Register.Body.Conformances.values().all(|Each| Each.Body.Holds));

	assert!(
		Register.Body.Certificates.values().all(|Each| Each.Validate().is_ok())
	);
}

#[test]
fn Solve_Realize_And_Parity_Obligations_Derive_From_Rows() {
	let Register = Canonical_Register();

	let Descriptor = Register.Descriptor_Of("SystemDescriptor:Land").unwrap();

	let Solve_Row = Solve::New(Descriptor);

	assert!(Solve_Row.Validate().is_ok());

	assert_eq!(Solve_Row.Plan_Count(), Descriptor.Projection_Count());

	for Realize_Row in Register.Body.Realizes.values() {
		assert!(Realize_Row.Validate().is_ok());

		assert!(Realize_Row.Is_Stable());
	}

	let Left = Register.Realization_Of("Realization:VSCodeRust").unwrap();

	let Right = Register.Realization_Of("Realization:VSCodeNode").unwrap();

	let Obligations = Derive_Obligations(
		Left,
		Right,
		crate::RelationKind::Enum::EquivalentTo,
	);

	assert_eq!(Obligations.len(), Left.Body.Canonical.len());

	assert!(Obligations.iter().all(|Each| Each.Holds && Each.Required));

	let Parity_Row = Parity::New(
		"Parity:Test",
		&Left.Body.RealizationID,
		&Right.Body.RealizationID,
		"Scope:Land",
		Obligations,
	);

	assert!(Parity_Row.Body.Holds);

	assert!(Parity_Row.Validate().is_ok());
}

#[test]
fn NegativeControlRejectsUnstableFixedPointAndUnprovenParity() {
	let Register = Canonical_Register();

	let Descriptor =
		Register.Descriptor_Of("SystemDescriptor:Land").unwrap().clone();

	let Realizations: Vec<_> =
		Register.Body.Realizations.values().cloned().collect();

	let mut Projections: Vec<_> =
		Register.Body.Projections.values().cloned().collect();

	Projections[0].Body.Digest = String::from("stale");

	let (Verify, Fixed, Certificate) = Verify_Fixed_Point(
		"System:Land",
		&Descriptor,
		&Realizations,
		&Projections,
		0,
	);

	assert!(!Verify.Body.Holds);

	assert!(!Fixed.Body.Stable);

	assert!(!Fixed.Holds());

	assert_eq!(Certificate.Body.Holds, Verify.Body.Equivalent);

	let Left =
		Register.Realization_Of("Realization:VSCodeRust").unwrap().clone();

	let mut Right =
		Register.Realization_Of("Realization:VSCodeNode").unwrap().clone();

	Right.Body.Canonical.retain(|Each| Each.as_str() != "Type:Certificate");

	Right.Refresh_Digest();

	let Obligations = Derive_Obligations(
		&Left,
		&Right,
		crate::RelationKind::Enum::EquivalentTo,
	);

	let Parity_Row = Parity::New(
		"Parity:Test",
		"Realization:VSCodeRust",
		"Realization:VSCodeNode",
		"Scope:Land",
		Obligations,
	);

	assert!(!Parity_Row.Body.Holds);

	assert!(Parity_Row.Body.Passed.Value() < Parity_Row.Body.Total.Value());

	let mut Broken = Realizations.clone();

	Broken[0] =
		Broken[0].clone().With_Status(crate::NoticeStatus::Enum::Missing);

	let (_, Broken_Fixed, _) = Verify_Fixed_Point(
		"System:Land",
		&Descriptor,
		&Broken,
		&Projections,
		0,
	);

	assert!(!Broken_Fixed.Body.Stable);

	let mut Stubbed = Canonical_Register();

	let Scope =
		Stubbed.Body.Scopes.get_mut(&String::from("Scope:Land")).unwrap();

	Scope.Body.Required[0].Status = crate::NoticeStatus::Enum::Stub;

	let Report = Check_Exactness(&Stubbed, "Scope:Land").unwrap();

	assert!(Report.Body.Covered.Value() < Report.Body.Required.Value());

	assert_eq!(Report.Body.Stub.Value(), 1);

	assert!(!Report.Is_Exact());

	let Evidence_Less = Certificate::New(
		CertificateFamily::Enum::Parity,
		"Parity:Test",
		"Scope:Land",
		"digest",
		true,
		"test",
		Vec::new(),
		"test",
	);

	assert!(Evidence_Less.Validate().is_err());

	let Self_Scope = SolutionScope::New("Scope:Self", "Self").With_Required(
		RequiredContainer::Struct::New(
			"Scope:Self",
			"Self",
			"TypeDescriptor",
			"test",
			"LandRust",
			crate::NoticeStatus::Enum::Implemented,
			true,
		),
	);

	assert!(Self_Scope.Validate().is_err());

	let Unstratified = {
		let mut Row = SystemDescriptor::New(
			"SystemDescriptor:Test",
			"Test",
			"Scope:Land",
			Descriptor.Body.Registry.clone(),
		);

		Row.Body.MetaLevel = 2;

		Row.Refresh_Digest();

		Row
	};

	assert!(Unstratified.Validate().is_err());

	let mut Empty = Canonical_Register();

	Empty.Register_Scope(SolutionScope::New("Scope:Empty", "Empty"));

	assert!(Check_Exactness(&Empty, "Scope:Empty").is_err());
}

#[test]
fn PositiveControlExactWhenEveryRequiredContainerIsVerified() {
	let mut Register = Canonical_Register();

	{
		let Scope =
			Register.Body.Scopes.get_mut(&String::from("Scope:Land")).unwrap();

		for Row in Scope.Body.Required.iter_mut() {
			Row.Status = crate::NoticeStatus::Enum::Verified;
		}
	}

	Register.Body.ResidualGaps.clear();

	if let Some(System_Row) =
		Register.Body.Systems.get_mut(&String::from("System:Land"))
	{
		System_Row.Body.ResidualGaps.clear();
	}

	let Descriptor =
		Register.Descriptor_Of("SystemDescriptor:Land").unwrap().clone();

	let Realizations: Vec<_> =
		Register.Body.Realizations.values().cloned().collect();

	let Projections: Vec<_> =
		Register.Body.Projections.values().cloned().collect();

	let (Verify, Fixed, Certificate) = Verify_Fixed_Point(
		"System:Land",
		&Descriptor,
		&Realizations,
		&Projections,
		0,
	);

	Register.Register_VerifyFixedPoint(Verify);

	Register.Register_FixedPoint(Fixed.clone());

	Register.Register_Certificate(Certificate);

	assert!(Register.Validate().is_ok());

	let Report = Check_Exactness(&Register, "Scope:Land").unwrap();

	assert!(Report.Is_Exact());

	assert_eq!(Report.Body.Fulfilled.Value(), 65);

	assert_eq!(Report.Fulfillment_Ratio(), 1.0);

	assert!(Report.Validate().is_ok());
}

#[test]
fn Closed_Families_Round_Trip_Canonical_Labels() {
	for Each in RealizationPlane::Enum::ALL {
		assert_eq!(
			RealizationPlane::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in RealizationLanguage::Enum::ALL {
		assert_eq!(
			RealizationLanguage::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in CertificateFamily::Enum::ALL {
		assert_eq!(
			CertificateFamily::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in EvidenceFamily::Enum::ALL {
		assert_eq!(EvidenceFamily::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in ConformanceCheckKind::Enum::ALL {
		assert_eq!(
			ConformanceCheckKind::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	assert!(RealizationPlane::Enum::VSCodeRust.Is_VSCode());

	assert!(RealizationPlane::Enum::LandRust.Is_Land());

	assert!(!RealizationPlane::Enum::BuildSystem.Is_VSCode());
}
