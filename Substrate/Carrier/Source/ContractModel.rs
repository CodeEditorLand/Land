//! # Carrier::ContractModel: shared typed behavior-contract helpers over the algebra
//!
//! ## Contract
//!
//! - One canonical owner for the behavior contracts every Substrate test and
//!   gate asserts: `Verify_Closed_Family` (unique canonical labels + exact
//!   From_Str round-trip + unknown refusal), `Verify_Absence` (absence law L7),
//!   `Verify_Present`, `Verify_Replace_By_Key` (one owner per key C6),
//!   `Verify_Bounded_Capacity` (capacity law L8),
//!   `Verify_Measurement_Additivity` (L8), `Verify_Coverage_Monotonicity`
//!   (L14), `Verify_Round_Trip` (projection round-trip L10) and
//!   `Assert_Held_Laws` (evaluates rows, refuses violations and returns law
//!   coverage).
//! - Every verifier returns a canonical `LawRow` via `Hold_Law`; tests and
//!   gates collect rows and pass them to `Assert_Held_Laws`/`Law_Coverage`
//!   instead of duplicating ad-hoc labels.
//! - Helpers are generic over closed families, keys, values and measurement
//!   counts; they never introduce a parallel registry, table or cache.
//!
//! ## Limits
//!
//! - Assertion/evidence helpers only; the owning module still owns the
//!   operation under test and each law's mechanical enforcement stays with its
//!   canonical owner.

use std::{collections::BTreeSet, fmt::Debug};

use crate::{
	ContainerCount,
	ContainerCoverage,
	ContainerRatio,
	Evaluate_Law_Rows,
	Hold_Law,
	LawRow,
};

/// Verifies one closed family: non-empty unique canonical labels, exact
/// `From_Str` round-trip for every `ALL` member, and refusal of a non-label
/// probe; returns a held `C1` law row.
pub fn Verify_Closed_Family<Value: Copy + Eq + Debug>(
	All: &[Value],

	Label: impl Fn(Value) -> &'static str,

	Parse: impl Fn(&str) -> Option<Value>,

	Witness: &str,
) -> LawRow {

	assert!(!All.is_empty(), "closed family must declare members: {Witness}");

	let mut Seen: BTreeSet<&'static str> = BTreeSet::new();

	for Value in All {
		let Text = Label(*Value);

		assert!(
			!Text.is_empty(),

			"closed family label must not be empty: {Witness}"
		);

		assert!(
			Seen.insert(Text),

			"duplicate closed family label `{Text}`: {Witness}"
		);

		assert_eq!(
			Parse(Text),

			Some(*Value),

			"closed family label `{Text}` must round-trip: {Witness}"
		);
	}

	let Probe = format!("{Witness} Unknown Label");

	assert!(
		Parse(&Probe).is_none(),

		"closed family must refuse an unknown label: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::CarrierSortTyping, Witness)
}

/// Verifies an absent optional/expected-unresolved value; returns a held `L7`
/// law row.
pub fn Verify_Absence<Value: PartialEq + Debug>(
	Observed: Option<Value>,

	Witness: &str,
) -> LawRow {

	assert!(
		Observed.is_none(),

		"expected absence, observed {Observed:?}: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::GraphAbsenceLaw, Witness)
}

/// Verifies a present value; returns a held `L7` law row.
pub fn Verify_Present<Value: PartialEq + Debug>(
	Observed: Option<Value>,

	Expected: Value,

	Witness: &str,
) -> LawRow {

	assert_eq!(
		Observed.as_ref(),

		Some(&Expected),

		"expected present value: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::GraphAbsenceLaw, Witness)
}

/// Verifies one-owner-per-key replacement: putting a second value under the
/// same key keeps the entry count and reads back the latest value; returns a
/// held `C6` law row.
pub fn Verify_Replace_By_Key<Value: Clone + PartialEq + Debug>(
	Key: &str,

	First: Value,

	Second: Value,

	Put: impl Fn(&str, Value),

	Read: impl Fn(&str) -> Option<Value>,

	Len: impl Fn() -> usize,

	Witness: &str,
) -> LawRow {

	Put(Key, First);

	let Count = Len();

	Put(Key, Second.clone());

	assert_eq!(
		Len(),

		Count,

		"replacing an existing key must not grow the collection: {Witness}"
	);

	assert_eq!(
		Read(Key),

		Some(Second),

		"the latest value owns the key: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::CarrierOneOwnerPerElement, Witness)
}

/// Verifies a bounded capacity invariant: capacity is at least one and the
/// retained length never exceeds it; returns a held `L8` law row.
pub fn Verify_Bounded_Capacity(
	Len: usize,

	Capacity: usize,

	Witness: &str,
) -> LawRow {

	assert!(Capacity >= 1, "capacity must be at least one: {Witness}");

	assert!(
		Len <= Capacity,

		"retained length {Len} exceeds capacity {Capacity}: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::GraphMeasurementAdditivity, Witness)
}

/// Verifies disjoint-set additivity: the measured total equals the sum of its
/// parts; returns a held `L8` law row.
pub fn Verify_Measurement_Additivity<Value: PartialEq + Debug>(
	Total: Value,

	Sum: Value,

	Witness: &str,
) -> LawRow {

	assert_eq!(
		Total, Sum,

		"measurement total must equal the sum of its parts: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::GraphMeasurementAdditivity, Witness)
}

/// Verifies coverage monotonicity: with the same covered count, increasing the
/// required count never increases the coverage ratio; both ratios must
/// validate. Returns a held `L14` law row.
pub fn Verify_Coverage_Monotonicity(
	Covered: ContainerCount,

	Required: ContainerCount,

	Larger: ContainerCount,

	Witness: &str,
) -> LawRow {

	assert!(
		Required.Value() <= Larger.Value(),

		"required count must not exceed the larger required count: {Witness}"
	);

	let Small = ContainerRatio::Coverage(Covered, Required);

	let Big = ContainerRatio::Coverage(Covered, Larger);

	Small.Validate().expect("valid coverage ratio");

	Big.Validate().expect("valid coverage ratio");

	assert!(
		Small.Ratio() >= Big.Ratio(),

		"coverage must be monotone over required sets: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::GraphCoverageMonotonicity, Witness)
}

/// Verifies a projection round-trip preserves the value; returns a held `L10`
/// law row.
pub fn Verify_Round_Trip<Value: PartialEq + Debug>(
	Original: Value,

	Round_Tripped: Value,

	Witness: &str,
) -> LawRow {

	assert_eq!(
		Original, Round_Tripped,

		"projection round-trip must preserve the value: {Witness}"
	);

	Hold_Law(crate::LawKind::Enum::GraphProjectionFunctoriality, Witness)
}

/// Evaluates every held law row, refuses any violation, and returns the law
/// coverage measured over the closed law count.
pub fn Assert_Held_Laws(Rows: &[LawRow]) -> ContainerCoverage {

	let Violations = Evaluate_Law_Rows(Rows);

	assert!(Violations.is_empty(), "violated contract laws: {Violations:?}");

	crate::Law_Coverage(Rows).expect("law coverage")
}

/// Laws the canonical contract coverage requires: closed-family typing (C1),
/// absence (L7), measurement additivity (L8), projection functoriality (L10)
/// and coverage monotonicity (L14).
pub fn Contract_Required_Laws() -> &'static [crate::LawKind::Enum] {

	&[
		crate::LawKind::Enum::CarrierSortTyping,

		crate::LawKind::Enum::GraphAbsenceLaw,

		crate::LawKind::Enum::GraphMeasurementAdditivity,

		crate::LawKind::Enum::GraphProjectionFunctoriality,

		crate::LawKind::Enum::GraphCoverageMonotonicity,
	]
}

/// Procedural closed-family contract rows derived from every canonical closed
/// family (`Define_Closed_Module!`/`Define_Closed_Enum!` metadata:
/// `ALL`/`As_Str`/`From_Str`) across core Carrier, the Canonical Type Ontology
/// and the Functionality taxonomy.
pub fn Closed_Family_Contract_Rows() -> Vec<LawRow> {

	let mut Rows: Vec<LawRow> = Vec::new();

	Rows.push(Verify_Closed_Family(
		crate::NoticeStatus::ALL,

		|Each| Each.As_Str(),

		crate::NoticeStatus::From_Str,

		"closed family NoticeStatus",
	));

	Rows.push(Verify_Closed_Family(
		crate::NoticeFacet::ALL,

		|Each| Each.As_Str(),

		crate::NoticeFacet::From_Str,

		"closed family NoticeFacet",
	));

	Rows.push(Verify_Closed_Family(
		crate::ChannelKind::ALL,

		|Each| Each.As_Str(),

		crate::ChannelKind::From_Str,

		"closed family ChannelKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::RelationKind::ALL,

		|Each| Each.As_Str(),

		crate::RelationKind::From_Str,

		"closed family RelationKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::PlaceholderState::ALL,

		|Each| Each.As_Str(),

		crate::PlaceholderState::From_Str,

		"closed family PlaceholderState",
	));

	Rows.push(Verify_Closed_Family(
		crate::ContainerDimension::ALL,

		|Each| Each.As_Str(),

		crate::ContainerDimension::From_Str,

		"closed family ContainerDimension",
	));

	Rows.push(Verify_Closed_Family(
		crate::SortKind::ALL,

		|Each| Each.As_Str(),

		crate::SortKind::From_Str,

		"closed family SortKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::EntityKind::ALL,

		|Each| Each.As_Str(),

		crate::EntityKind::From_Str,

		"closed family EntityKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::NodeKind::ALL,

		|Each| Each.As_Str(),

		crate::NodeKind::From_Str,

		"closed family NodeKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::LawFamily::ALL,

		|Each| Each.As_Str(),

		crate::LawFamily::From_Str,

		"closed family LawFamily",
	));

	Rows.push(Verify_Closed_Family(
		crate::LawKind::ALL,

		|Each| Each.As_Str(),

		crate::LawKind::From_Str,

		"closed family LawKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::ConnectorKind::ALL,

		|Each| Each.As_Str(),

		crate::ConnectorKind::From_Str,

		"closed family ConnectorKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::ProjectionKind::ALL,

		|Each| Each.As_Str(),

		crate::ProjectionKind::From_Str,

		"closed family ProjectionKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::MetaType::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::MetaType::From_Str,

		"closed family MetaType",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::TypeFamily::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::TypeFamily::From_Str,

		"closed family TypeFamily",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::TypeCategory::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::TypeCategory::From_Str,

		"closed family TypeCategory",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::TypeRole::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::TypeRole::From_Str,

		"closed family TypeRole",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::Capability::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::Capability::From_Str,

		"closed family Capability",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::Slot::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::Slot::From_Str,

		"closed family Slot",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::FrameworkStatus::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::FrameworkStatus::From_Str,

		"closed family FrameworkStatus",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::MigrationStatus::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::MigrationStatus::From_Str,

		"closed family MigrationStatus",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::CompatibilityRequirement::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::CompatibilityRequirement::From_Str,

		"closed family CompatibilityRequirement",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::DeclarationKind::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::DeclarationKind::From_Str,

		"closed family DeclarationKind",
	));

	Rows.push(Verify_Closed_Family(
		crate::Ontology::FieldChange::ALL,

		|Each| Each.As_Str(),

		crate::Ontology::FieldChange::From_Str,

		"closed family FieldChange",
	));

	Rows.push(Verify_Closed_Family(
		crate::FunctionalityFamily::ALL,

		|Each| Each.As_Str(),

		crate::FunctionalityFamily::From_Str,

		"closed family FunctionalityFamily",
	));

	Rows.push(Verify_Closed_Family(
		crate::FunctionalityPrimitive::ALL,

		|Each| Each.As_Str(),

		crate::FunctionalityPrimitive::From_Str,

		"closed family FunctionalityPrimitive",
	));

	Rows.push(Verify_Closed_Family(
		crate::FunctionalityPlane::ALL,

		|Each| Each.As_Str(),

		crate::FunctionalityPlane::From_Str,

		"closed family FunctionalityPlane",
	));

	Rows.push(Verify_Closed_Family(
		crate::FunctionalityGeneration::ALL,

		|Each| Each.As_Str(),

		crate::FunctionalityGeneration::From_Str,

		"closed family FunctionalityGeneration",
	));

	Rows
}

/// Contract rows derived from one FunctionalityRegistry and its TypeRegistry
/// projection: every registry row projects into the canonical TypeRegistry
/// under the same TypeID.
pub fn Functionality_Contract_Rows(
	Registry: &crate::FunctionalityRegistry,
) -> Vec<LawRow> {

	let mut Rows = Closed_Family_Contract_Rows();

	let Types = Registry.To_TypeRegistry();

	for Row in Registry.Rows() {
		let ID = Row.Body.ID.clone();

		Rows.push(Verify_Present(
			Types.Get(&ID).map(|Each| Each.Body.TypeID.clone()),

			ID,

			"functionality row projects into TypeRegistry",
		));
	}

	Rows
}

/// The complete procedural contract coverage rows: closed families,
/// Functionality/TypeRegistry descriptor projection, absence of an unknown
/// registry id, measurement count additivity and coverage monotonicity.
pub fn Contract_Law_Rows() -> Vec<LawRow> {

	let Probe = crate::Functionality::New(
		"Contract:Probe",

		"Probe",

		crate::FunctionalityFamily::Enum::Test,

		crate::FunctionalityPlane::Enum::Substrate,

		"Carrier",

		"Substrate/Carrier/Source/ContractModel.rs",
	);

	let Registry = crate::FunctionalityRegistry::From_Rows(vec![Probe]);

	let mut Rows = Functionality_Contract_Rows(&Registry);

	Rows.push(Verify_Absence(
		Registry.Get("Contract:Missing").map(|Each| Each.Body.ID.clone()),

		"unknown functionality id is absent",
	));

	Rows.push(Verify_Measurement_Additivity(
		Registry.Measure().Count,

		ContainerCount::New(1),

		"functionality registry measure count equals its Container rows",
	));

	Rows.push(Verify_Coverage_Monotonicity(
		ContainerCount::New(1),

		ContainerCount::New(2),

		ContainerCount::New(4),

		"coverage is monotone over required Container sets",
	));

	Rows
}

/// Coverage of the required contract laws held by `Contract_Law_Rows`, measured
/// as covered/required Containers (not all 28 algebra laws; the required
/// contract law set).
pub fn Contract_Coverage()

-> Result<ContainerCoverage, crate::ContainerMeasureError> {

	let Rows = Contract_Law_Rows();

	let Required = Contract_Required_Laws();

	let mut Covered: u64 = 0;

	for Law in Required {
		if Rows.iter().any(|Row| {
			Row.Body.Holds && Row.Body.Law == *Law && Row.Validate().is_ok()
		}) {
			Covered += 1;
		}
	}

	crate::New_Coverage(
		"contract-coverage",

		ContainerCount::New(Covered),

		ContainerCount::New(Required.len() as u64),
	)
}

/// Law coverage over the full closed law registry for the generated contract
/// rows.
pub fn Contract_Law_Coverage()

-> Result<ContainerCoverage, crate::ContainerMeasureError> {

	crate::Law_Coverage(&Contract_Law_Rows())
}

/// Asserts every generated contract law row holds and returns its law coverage.
pub fn Assert_Contract_Coverage() -> ContainerCoverage {

	Assert_Held_Laws(&Contract_Law_Rows())
}
