//! # Carrier::Test::Alembic::Alembic_Register_Benchmark_And_Monotonicity: register/benchmark contract
//!
//! ## Contract
//!
//! - Register view keys flows by FlowID, replaces on re-registration, filters
//!   by transformation/ owner/state, aggregates travel/genetic-distance/reuse
//!   in ContainerRatio units and measures in Container units (1 flow = 1 C).
//! - Benchmark validates, derives the alembicness score and travel coverage,
//!   projects to a benchmark report row, and is monotone: a better flow never
//!   lowers travel or raises genetic distance.
//! - Negative controls refuse key mismatch, invalid flow bodies, out-of-range
//!   benchmark ratios and count mismatch.

use Carrier::{
	AlembicFlow,
	AlembicRegister,
	AlembicRegisterRow,
	AlembicTransformation,
	ContainerCount,
	ContainerRatio,
	NoticeStatus,
	Ontology::Relations::TypeRelationRow,
	Seed_Register,
	Validate_Alembic_Register,
};

fn Flow(
	ID: &str,

	Owner: &str,

	Transformation: AlembicTransformation::Enum,

	Travel: (u64, u64),

	Distance: (u64, u64),

	State: NoticeStatus::Enum,
) -> AlembicFlow {
	AlembicFlow::New(ID, ID, Transformation, "source", "target", Owner)
		.With_Touched("Touched.rs")
		.With_Restatement("canonical restatement")
		.With_Generalized("generalized reusable type")
		.With_Reuse_Link(TypeRelationRow::Struct::New(
			String::from(ID),
			String::from("Carrier::Container"),
			Carrier::RelationKind::Enum::Implements,
			String::from("reuse"),
		))
		.With_Witness(true, "witness")
		.With_Travel(Travel.0, Travel.1)
		.With_Genetic_Distance(Distance.0, Distance.1)
		.With_State(State)
}

#[test]
fn Measure_Alembic_Register_Benchmark_And_Monotonicity() {
	let A = Flow(
		"Flow:A",
		"owner-a",
		AlembicTransformation::Enum::Generalize,
		(4, 4),
		(0, 4),
		NoticeStatus::Enum::Implemented,
	);

	let B = Flow(
		"Flow:B",
		"owner-b",
		AlembicTransformation::Enum::Consolidate,
		(2, 4),
		(1, 4),
		NoticeStatus::Enum::Implemented,
	);

	let Register = AlembicRegister::New().With(A.clone()).With(B.clone());

	assert_eq!(Register.Len(), 2);

	assert!(!Register.Is_Empty());

	assert!(Register.Contains("Flow:A"));

	assert_eq!(
		Register.Get("Flow:A").map(|Each| Each.Body.Owner.as_str()),
		Some("owner-a")
	);

	assert_eq!(
		Register.IDs(),
		vec![String::from("Flow:A"), String::from("Flow:B")]
	);

	assert_eq!(
		Register
			.By_Transformation(AlembicTransformation::Enum::Generalize)
			.len(),
		1
	);

	assert_eq!(Register.By_Owner("owner-b").len(), 1);

	assert_eq!(Register.By_State(NoticeStatus::Enum::Implemented).len(), 2);

	assert!(Register.Validate().is_ok());

	assert_eq!(
		Register.Travel(),
		ContainerRatio::New(ContainerCount::New(6), ContainerCount::New(8))
	);

	assert_eq!(
		Register.Genetic_Distance(),
		ContainerRatio::New(ContainerCount::New(1), ContainerCount::New(8))
	);

	assert_eq!(
		Register.Reuse(),
		ContainerRatio::New(ContainerCount::New(2), ContainerCount::New(2))
	);

	assert_eq!(Register.Consolidations(), ContainerCount::Zero());

	assert_eq!(Register.Deletions(), ContainerCount::Zero());

	let Measure = Register.Measure();

	assert!(Measure.Validate().is_ok());

	assert_eq!(Measure.Count, ContainerCount::New(2));

	assert_eq!(
		Measure.Coverage,
		ContainerRatio::Coverage(
			ContainerCount::New(2),
			ContainerCount::New(2)
		)
	);

	assert_eq!(
		Measure.Fulfillment,
		ContainerRatio::Fulfillment(
			ContainerCount::New(2),
			ContainerCount::New(2)
		)
	);

	assert!(
		Measure.Support_Score.Value() >= 0.0
			&& Measure.Support_Score.Value() <= 100.0
	);

	let Benchmark = Register.Benchmark();

	assert!(Benchmark.Validate().is_ok());

	assert!(Benchmark.Complete);

	assert_eq!(Benchmark.Flows, ContainerCount::New(2));

	assert_eq!(Benchmark.Travel, Register.Travel());

	assert_eq!(Benchmark.GeneticDistance, Register.Genetic_Distance());

	assert_eq!(Benchmark.Reuse, Register.Reuse());

	let Score = Benchmark.Alembic_Score();

	assert!(Score.Validate().is_ok());

	assert!(Score.Value() > 0.0);

	let Coverage = Benchmark.Travel_Coverage().expect("travel coverage");

	assert!(Coverage.Validate().is_ok());

	let Report = Register.To_Benchmark_Report();

	assert!(Report.Validate().is_ok());

	assert_eq!(Report.Body.Benchmark, Benchmark);

	let Better = Flow(
		"Flow:C",
		"owner-c",
		AlembicTransformation::Enum::Deduplicate,
		(4, 4),
		(0, 4),
		NoticeStatus::Enum::Implemented,
	);

	let Extended = Register.clone().With(Better);

	assert!(Extended.Travel().Ratio() >= Register.Travel().Ratio());

	assert!(
		Extended.Genetic_Distance().Ratio()
			<= Register.Genetic_Distance().Ratio()
	);

	assert!(
		Extended.Benchmark().Alembic_Score().Value()
			>= Benchmark.Alembic_Score().Value()
	);

	let Replaced = Register.clone().With(A.clone());

	assert_eq!(Replaced.Len(), 2);

	let mut Wrong_Key = AlembicRegisterRow::Struct {
		RegisterID: String::from("AlembicRegister:Land"),

		Name: String::from("Alembic"),
		..AlembicRegisterRow::Struct::default()
	};

	let _ = Wrong_Key.Flows.insert(String::from("Flow:Wrong"), A.clone());

	assert!(Validate_Alembic_Register(&Wrong_Key).is_err());

	let mut Invalid = A.Body.clone();

	Invalid.Witness = String::new();

	let mut Bad = AlembicRegister::New();

	let _ = Bad.Body.Flows.insert(
		String::from("Flow:Bad"),
		AlembicFlow::From_Body(String::from("Flow:Bad"), Invalid),
	);

	assert!(Validate_Alembic_Register(&Bad.Body).is_err());

	let Seed = Seed_Register();

	assert!(!Seed.Is_Empty());

	assert!(Seed.Validate().is_ok());

	assert!(Seed.Benchmark().Validate().is_ok());

	let mut Bad_Benchmark = Benchmark.clone();

	Bad_Benchmark.Travel =
		ContainerRatio::New(ContainerCount::New(9), ContainerCount::New(8));

	assert!(Bad_Benchmark.Validate().is_err());

	let mut Bad_Count = Benchmark.clone();

	Bad_Count.Flows = ContainerCount::New(9);

	assert!(Bad_Count.Validate().is_err());
}
