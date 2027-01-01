//! # Carrier::Test::Alembic::Alembic_Seed_Register_Validates_And_Holds_Laws: procedural register contract
//!
//! ## Contract
//!
//! - `Seed_Flows()`/`Seed_Register()` produce unique, preserved flows that
//!   validate and project to valid TypeDescriptor, TypeRegistry, TypeGraph,
//!   Equivalence and Parity rows; complete flows are implemented and
//!   in-progress flows name shared follow-ups (A7).
//! - Every closed Alembic law A1-A8 is present and holds; Law_Coverage is
//!   measured over the closed law set and matches the distinct held laws.
//! - The seed benchmark validates, is complete and aligned (travel high,
//!   genetic distance low), and the closed transformation family round-trips.

use std::collections::BTreeSet;

use Carrier::{
	AlembicTransformation,
	LawFamily,
	LawKind,
	Seed_Flows,
	Seed_Register,
};

#[test]
fn Validate_Alembic_Seed_Register_And_Hold_Laws() {
	let Flows = Seed_Flows();

	let Register = Seed_Register();

	assert!(!Flows.is_empty());

	assert_eq!(Register.Len(), Flows.len());

	assert!(Register.Validate().is_ok());

	let mut IDs = BTreeSet::new();

	let mut Complete_Count = 0usize;

	for Flow in Register.Flows() {
		assert!(IDs.insert(Flow.Body.FlowID.clone()), "flow ids are unique");

		assert!(Flow.Validate().is_ok());

		if Flow.Is_Complete() {
			Complete_Count += 1;
		} else {
			assert!(
				!Flow.Body.FollowUps.is_empty(),
				"in-progress flow {} names shared follow-ups",
				Flow.Body.FlowID
			);
		}

		assert!(Flow.Body.Preserved && !Flow.Body.Witness.trim().is_empty());

		assert!(!Flow.Body.Touched.is_empty());

		assert!(!Flow.Body.CanonicalRestatement.trim().is_empty());

		assert!(!Flow.Body.Generalized.trim().is_empty());

		assert!(!Flow.Body.ReuseLinks.is_empty());

		assert!(Flow.To_TypeDescriptor().Validate().is_ok());

		assert!(Flow.To_Equivalence().Validate().is_ok());

		assert!(Flow.To_Parity().Validate().is_ok());
	}

	assert!(Complete_Count > 0);

	let Laws = Register.Law_Rows();

	assert!(Carrier::Evaluate_Law_Rows(&Laws).is_empty());

	let Alembic_Laws: Vec<LawKind::Enum> = LawKind::Enum::ALL
		.iter()
		.copied()
		.filter(|Each| Each.Family() == LawFamily::Enum::Alembic)
		.collect();

	assert!(!Alembic_Laws.is_empty());

	for Law in &Alembic_Laws {
		assert!(
			Laws.iter().any(|Each| Each.Body.Law == *Law && Each.Body.Holds),
			"law {} holds",
			Law.As_Str()
		);
	}

	let Coverage = Carrier::Law_Coverage(&Laws).expect("law coverage");

	assert!(Coverage.Validate().is_ok());

	assert_eq!(
		Coverage.Body.Ratio.Denominator,
		Carrier::ContainerCount::New(LawKind::Enum::ALL.len() as u64)
	);

	let Distinct: BTreeSet<String> = Laws
		.iter()
		.filter(|Each| Each.Body.Holds)
		.map(|Each| Each.Body.Law.As_Str().to_string())
		.collect();

	assert_eq!(
		Coverage.Body.Ratio.Numerator,
		Carrier::ContainerCount::New(Distinct.len() as u64)
	);

	let Registry = Register.To_TypeRegistry();

	assert!(Registry.Validate().is_ok());

	assert!(Registry.Graph().Validate().is_ok());

	for Equivalence in Register.Equivalences() {
		assert!(Equivalence.Validate().is_ok());

		assert!(Equivalence.Body.Holds && Equivalence.Holds_With_Witness());
	}

	for Parity in Register.Parities() {
		assert!(Parity.Validate().is_ok());

		assert!(Parity.Body.Holds && !Parity.Body.CertificateID.is_empty());
	}

	let Benchmark = Register.Benchmark();

	assert!(Benchmark.Validate().is_ok());

	assert_eq!(Benchmark.Complete, Complete_Count == Register.Len());

	assert!(Benchmark.Is_Aligned());

	assert!(Benchmark.Travel.Ratio() > 0.0);

	assert!(Benchmark.GeneticDistance.Ratio() <= 0.5);

	assert!(Benchmark.Reuse.Ratio() >= 0.5);

	assert!(Benchmark.Alembic_Score().Validate().is_ok());

	assert!(Register.Measure().Validate().is_ok());

	for Transformation in AlembicTransformation::Enum::ALL {
		assert_eq!(
			AlembicTransformation::Enum::From_Str(Transformation.As_Str()),
			Some(*Transformation)
		);
	}
}
