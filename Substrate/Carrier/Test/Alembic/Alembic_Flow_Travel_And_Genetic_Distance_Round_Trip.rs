//! # Carrier::Test::Alembic::Alembic_Flow_Travel_And_Genetic_Distance_Round_Trip: flow contract
//!
//! ## Contract
//!
//! - A flow row round-trips identity, transformation, ratios, witness and
//!   state, counts as 1 C, validates, and projects to
//!   TypeDescriptor/Equivalence/Parity rows that validate.
//! - Every Alembic law A1-A8 holds on a complete flow and is reported when its
//!   invariant fails.
//! - Negative controls refuse unwitnessed preservation, out-of-range ratios,
//!   empty touched/ restatement/generalized slots and unresolved flows without
//!   shared follow-ups.

use Carrier::{
	AlembicFlow,
	AlembicFlowFields,
	AlembicTransformation,
	ContainerCount,
	ContainerRatio,
	NoticeStatus,
	Ontology::Relations::TypeRelationRow,
	RelationKind,
	Validate_Alembic_Flow,
};

#[test]
fn Round_Trip_Alembic_Flow_Travel_And_Genetic_Distance() {
	let Link = TypeRelationRow::Struct::New(
		String::from("Flow:Probe"),
		String::from("Carrier::Container"),
		RelationKind::Enum::Implements,
		String::from("reuses"),
	);

	let Flow = AlembicFlow::New(
		"Flow:Probe",
		"Probe alembic flow",
		AlembicTransformation::Enum::Generalize,
		"legacy:row",
		"Carrier::Container",
		"probe-owner",
	)
	.With_Touched("Probe/File.rs")
	.With_Restatement("one Container<Subject: Kind> row")
	.With_Generalized("Container row constructor")
	.With_Reuse_Link(Link)
	.With_Witness(true, "semantics preserved")
	.With_Travel(4, 4)
	.With_Genetic_Distance(0, 4)
	.With_Consolidation("four copies -> one row")
	.With_Deletion("legacy shim")
	.With_State(NoticeStatus::Enum::Implemented);

	assert_eq!(Flow.Id(), "Flow:Probe");

	assert_eq!(Flow.Body.FlowID, "Flow:Probe");

	assert!(Flow.Validate().is_ok());

	assert!(Flow.Is_Complete());

	assert_eq!(Flow.Container_Count(), ContainerCount::One());

	assert_eq!(
		Flow.Body.Travel,
		ContainerRatio::New(ContainerCount::New(4), ContainerCount::New(4))
	);

	assert!(Flow.Body.Transformation.Is_Generalizing());

	let Descriptor = Flow.To_TypeDescriptor();

	assert!(Descriptor.Validate().is_ok());

	assert_eq!(
		Descriptor.Body.Family,
		Carrier::Ontology::TypeFamily::Enum::Transformation
	);

	assert_eq!(
		Descriptor.Body.Category,
		Carrier::Ontology::TypeCategory::Enum::Transformation
	);

	assert!(
		Descriptor.Body.Aliases.iter().any(|Each| Each == "Alembic:Flow:Probe")
	);

	assert!(
		Descriptor
			.Body
			.Relations
			.iter()
			.all(|Each| Each.Source == Descriptor.Id())
	);

	assert!(Descriptor.Body.Relations.iter().any(|Each| {
		Each.Relation == Carrier::RelationKind::Enum::IsA
			&& Each.Target == "Schema"
	}));

	assert!(Descriptor.Body.Relations.iter().any(|Each| {
		Each.Relation == Carrier::RelationKind::Enum::Contains
			&& Each.Target == "Entity"
	}));

	assert_eq!(Flow.Reuse_Rows(), Flow.Body.ReuseLinks);

	let Equivalence = Flow.To_Equivalence();

	assert!(Equivalence.Validate().is_ok());

	assert!(Equivalence.Body.Holds && Equivalence.Holds_With_Witness());

	let Parity = Flow.To_Parity();

	assert!(Parity.Validate().is_ok());

	assert!(Parity.Body.Holds);

	assert!(!Parity.Body.CertificateID.is_empty());

	let Laws = Flow.Law_Rows();

	assert!(Carrier::Evaluate_Law_Rows(&Laws).is_empty());

	assert!(Laws.iter().all(|Each| Each.Body.Holds));

	for Law in Carrier::LawKind::Enum::ALL {
		if Law.Family() == Carrier::LawFamily::Enum::Alembic {
			assert!(
				Laws.iter()
					.any(|Each| Each.Body.Law == *Law && Each.Body.Holds),
				"law {} holds",
				Law.As_Str()
			);
		}
	}

	let Check = |Change: &dyn Fn(&mut AlembicFlowFields::Struct)| {
		let mut Body = Flow.Body.clone();

		Change(&mut Body);

		Validate_Alembic_Flow(&Body)
	};

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.Preserved = true;

			Body.Witness = String::new();
		})
		.is_err()
	);

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.Travel = ContainerRatio::New(
				ContainerCount::New(5),
				ContainerCount::New(4),
			);
		})
		.is_err()
	);

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.GeneticDistance = ContainerRatio::New(
				ContainerCount::New(5),
				ContainerCount::New(4),
			);
		})
		.is_err()
	);

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.Touched.clear();
		})
		.is_err()
	);

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.CanonicalRestatement = String::new();
		})
		.is_err()
	);

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.Generalized = String::new();
		})
		.is_err()
	);

	assert!(
		Check(&|Body: &mut AlembicFlowFields::Struct| {
			Body.State = NoticeStatus::Enum::Missing;

			Body.FollowUps.clear();
		})
		.is_err()
	);

	let mut No_Reuse = Flow.clone();

	No_Reuse.Body.ReuseLinks.clear();

	let Violations = Carrier::Evaluate_Law_Rows(&No_Reuse.Law_Rows());

	assert!(Violations.iter().any(|Each| {
		Each.Law == Carrier::LawKind::Enum::AlembicReuseMaximality
	}));

	let mut Unwitnessed = Flow.clone();

	Unwitnessed.Body.Witness = String::new();

	let Violations = Carrier::Evaluate_Law_Rows(&Unwitnessed.Law_Rows());

	assert!(Violations.iter().any(|Each| {
		Each.Law == Carrier::LawKind::Enum::AlembicSemanticPreservation
	}));

	assert!(!Unwitnessed.To_Equivalence().Body.Holds);
}
