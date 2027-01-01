//! # Carrier::LawModel: the closed stratified algebra law registry and typed law rows
//!
//! ## Contract
//!
//! - `LawKind::Enum` is the one closed law family: Carrier laws C1-C6,
//!   Graph/Container laws L1-L14, Nesting laws N1-N8 and Alembic laws A1-A8.
//!   Each law carries its canonical code (`As_Str`), descriptive name (`Name`),
//!   statement (`Statement`) and family (`Family`); no parallel law table.
//! - `LawFamily::Enum` is closed: Carrier, Graph, Nesting, Alembic.
//! - `LawRow = Container<LawSubject>` is the typed law row: `LawFields::Struct
//!   { Law, Holds, Witness }`; `Hold_Law`/`Violate_Law` build rows,
//!   `Evaluate_Law` refuses a violated law, `Evaluate_Law_Rows` reports every
//!   violated row, and `Law_Coverage` measures held laws over the required law
//!   count as a `ContainerCoverage`.
//! - Laws are type-system behavior contracts: gates and behavior tests consume
//!   these law kinds and rows instead of duplicating ad-hoc law labels.
//!
//! ## Limits
//!
//! - Registry and evaluation only; each law's mechanical enforcement stays with
//!   the canonical owner (core types, Maintain validators and gates).

// Closed law family.
crate::Define_Closed_Module!(
	LawFamily,

	Default = Carrier,

	Carrier,

	Graph,

	Nesting,

	Alembic
);

// Closed algebra law family: C1-C6 Carrier laws, L1-L14 Graph/Container laws,
// N1-N8 Nesting laws, A1-A8 Alembic laws.
crate::Define_Closed_Module!(
	LawKind,

	Labels = [
		"C1", "C2", "C3", "C4", "C5", "C6", "L1", "L2", "L3", "L4", "L5", "L6",

		"L7", "L8", "L9", "L10", "L11", "L12", "L13", "L14", "N1", "N2", "N3",

		"N4", "N5", "N6", "N7", "N8", "A1", "A2", "A3", "A4", "A5", "A6", "A7",

		"A8"
	],

	Default = CarrierSortTyping,

	CarrierSortTyping,

	CarrierInterpretHomomorphism,

	CarrierStratifiedLevels,

	CarrierNoErasedValue,

	CarrierSyntaxSemanticsDistinction,

	CarrierOneOwnerPerElement,

	GraphTypedSchema,

	GraphIdentityUniqueness,

	GraphWellFoundedContainment,

	GraphAcyclicContainment,

	GraphSlotFacetExclusivity,

	GraphMinimalAtomBasis,

	GraphAbsenceLaw,

	GraphMeasurementAdditivity,

	GraphSingleGraphSource,

	GraphProjectionFunctoriality,

	GraphOperationsSeparateFromEntities,

	GraphNoParallelRoots,

	GraphCompositionAssociativity,

	GraphCoverageMonotonicity,

	NestingSelfSimilarity,

	NestingUniformNodeType,

	NestingTypedContainment,

	NestingIdentityViaRowsAndLinks,

	NestingWellFoundedness,

	NestingSubtreeMeasurement,

	NestingSingleMembersView,

	NestingMostNestableContainer,

	AlembicSemanticPreservation,

	AlembicCanonicalRestatement,

	AlembicReuseMaximality,

	AlembicGeneticDistanceMinimality,

	AlembicConsolidationMonotonicity,

	AlembicBenchmarkMeasurability,

	AlembicFollowUpCompleteness,

	AlembicEquivalenceCertificate
);

impl LawKind::Enum {

	/// Descriptive law name.
	pub const fn Name(self) -> &'static str {
		match self {
			Self::CarrierSortTyping => "CarrierSortTyping",

			Self::CarrierInterpretHomomorphism => {
				"CarrierInterpretHomomorphism"
			},

			Self::CarrierStratifiedLevels => "CarrierStratifiedLevels",

			Self::CarrierNoErasedValue => "CarrierNoErasedValue",

			Self::CarrierSyntaxSemanticsDistinction => {
				"CarrierSyntaxSemanticsDistinction"
			},

			Self::CarrierOneOwnerPerElement => "CarrierOneOwnerPerElement",

			Self::GraphTypedSchema => "GraphTypedSchema",

			Self::GraphIdentityUniqueness => "GraphIdentityUniqueness",

			Self::GraphWellFoundedContainment => "GraphWellFoundedContainment",

			Self::GraphAcyclicContainment => "GraphAcyclicContainment",

			Self::GraphSlotFacetExclusivity => "GraphSlotFacetExclusivity",

			Self::GraphMinimalAtomBasis => "GraphMinimalAtomBasis",

			Self::GraphAbsenceLaw => "GraphAbsenceLaw",

			Self::GraphMeasurementAdditivity => "GraphMeasurementAdditivity",

			Self::GraphSingleGraphSource => "GraphSingleGraphSource",

			Self::GraphProjectionFunctoriality => {
				"GraphProjectionFunctoriality"
			},

			Self::GraphOperationsSeparateFromEntities => {
				"GraphOperationsSeparateFromEntities"
			},

			Self::GraphNoParallelRoots => "GraphNoParallelRoots",

			Self::GraphCompositionAssociativity => {
				"GraphCompositionAssociativity"
			},

			Self::GraphCoverageMonotonicity => "GraphCoverageMonotonicity",

			Self::NestingSelfSimilarity => "NestingSelfSimilarity",

			Self::NestingUniformNodeType => "NestingUniformNodeType",

			Self::NestingTypedContainment => "NestingTypedContainment",

			Self::NestingIdentityViaRowsAndLinks => {
				"NestingIdentityViaRowsAndLinks"
			},

			Self::NestingWellFoundedness => "NestingWellFoundedness",

			Self::NestingSubtreeMeasurement => "NestingSubtreeMeasurement",

			Self::NestingSingleMembersView => "NestingSingleMembersView",

			Self::NestingMostNestableContainer => {
				"NestingMostNestableContainer"
			},

			Self::AlembicSemanticPreservation => "AlembicSemanticPreservation",

			Self::AlembicCanonicalRestatement => "AlembicCanonicalRestatement",

			Self::AlembicReuseMaximality => "AlembicReuseMaximality",

			Self::AlembicGeneticDistanceMinimality => {
				"AlembicGeneticDistanceMinimality"
			},

			Self::AlembicConsolidationMonotonicity => {
				"AlembicConsolidationMonotonicity"
			},

			Self::AlembicBenchmarkMeasurability => {
				"AlembicBenchmarkMeasurability"
			},

			Self::AlembicFollowUpCompleteness => "AlembicFollowUpCompleteness",

			Self::AlembicEquivalenceCertificate => {
				"AlembicEquivalenceCertificate"
			},
		}
	}

	/// Family of this law.
	pub const fn Family(self) -> super::LawFamily::Enum {
		match self {
			Self::CarrierSortTyping
			| Self::CarrierInterpretHomomorphism
			| Self::CarrierStratifiedLevels
			| Self::CarrierNoErasedValue
			| Self::CarrierSyntaxSemanticsDistinction
			| Self::CarrierOneOwnerPerElement => super::LawFamily::Enum::Carrier,

			Self::GraphTypedSchema
			| Self::GraphIdentityUniqueness
			| Self::GraphWellFoundedContainment
			| Self::GraphAcyclicContainment
			| Self::GraphSlotFacetExclusivity
			| Self::GraphMinimalAtomBasis
			| Self::GraphAbsenceLaw
			| Self::GraphMeasurementAdditivity
			| Self::GraphSingleGraphSource
			| Self::GraphProjectionFunctoriality
			| Self::GraphOperationsSeparateFromEntities
			| Self::GraphNoParallelRoots
			| Self::GraphCompositionAssociativity
			| Self::GraphCoverageMonotonicity => super::LawFamily::Enum::Graph,

			Self::NestingSelfSimilarity
			| Self::NestingUniformNodeType
			| Self::NestingTypedContainment
			| Self::NestingIdentityViaRowsAndLinks
			| Self::NestingWellFoundedness
			| Self::NestingSubtreeMeasurement
			| Self::NestingSingleMembersView
			| Self::NestingMostNestableContainer => super::LawFamily::Enum::Nesting,

			Self::AlembicSemanticPreservation
			| Self::AlembicCanonicalRestatement
			| Self::AlembicReuseMaximality
			| Self::AlembicGeneticDistanceMinimality
			| Self::AlembicConsolidationMonotonicity
			| Self::AlembicBenchmarkMeasurability
			| Self::AlembicFollowUpCompleteness
			| Self::AlembicEquivalenceCertificate => super::LawFamily::Enum::Alembic,
		}
	}

	/// Canonical law statement.
	pub const fn Statement(self) -> &'static str {
		match self {
			Self::CarrierSortTyping => {
				"Every carrier is indexed by a closed Sort and carries that sort's typed value."
			},

			Self::CarrierInterpretHomomorphism => {
				"Interpretation maps Term syntax homomorphically onto Carrier semantics."
			},

			Self::CarrierStratifiedLevels => {
				"Carrier sorts are stratified; higher levels contain lower levels, never themselves."
			},

			Self::CarrierNoErasedValue => {
				"No carrier value is an erased Any/JSON bag."
			},

			Self::CarrierSyntaxSemanticsDistinction => {
				"Term syntax and Carrier semantics are distinct with an interpretation between them."
			},

			Self::CarrierOneOwnerPerElement => {
				"Every carrier element has exactly one canonical owner."
			},

			Self::GraphTypedSchema => {
				"Every Container row is typed by a Kind schema with typed slots."
			},

			Self::GraphIdentityUniqueness => {
				"EntityID/NoticeID are unique and every Ref resolves to an existing entity."
			},

			Self::GraphWellFoundedContainment => {
				"Containment is stratified and well-founded."
			},

			Self::GraphAcyclicContainment => {
				"Contains/PartOf links are acyclic; cycles only use explicit non-containment relations."
			},

			Self::GraphSlotFacetExclusivity => {
				"Each concept has one owner: a slot or a facet, never both."
			},

			Self::GraphMinimalAtomBasis => {
				"Atoms are minimal Containers with no child Containers and no synonym atoms."
			},

			Self::GraphAbsenceLaw => {
				"Optional values are Option<Value>; expected unresolved entities are Placeholder; links resolve to existing EntityID and never have a null target."
			},

			Self::GraphMeasurementAdditivity => {
				"Measurement dimensions are closed, units are Container units, and disjoint-set quantities add without double counting."
			},

			Self::GraphSingleGraphSource => {
				"Members/Children are derived views over Contains/PartOf links; no parallel child-list storage exists."
			},

			Self::GraphProjectionFunctoriality => {
				"Every generated projection is a homomorphism of the Notice/Link graph."
			},

			Self::GraphOperationsSeparateFromEntities => {
				"Operations and effects stay separate from Entity algebra."
			},

			Self::GraphNoParallelRoots => {
				"No parallel roots (Surface) and no erased Any/JSON bag exist."
			},

			Self::GraphCompositionAssociativity => {
				"Link composition is associative with identity links."
			},

			Self::GraphCoverageMonotonicity => {
				"Coverage is covered/required, fulfillment is fulfilled/required, and both are monotone over required sets."
			},

			Self::NestingSelfSimilarity => {
				"A Container can contain Containers of any Kind including itself."
			},

			Self::NestingUniformNodeType => {
				"Every nested node is a Container with one uniform row type."
			},

			Self::NestingTypedContainment => {
				"A Container nests only in a parent Container whose Kind permits it through slots or Contains/PartOf links."
			},

			Self::NestingIdentityViaRowsAndLinks => {
				"Nesting identity and storage are rows plus links, not an embedded tree."
			},

			Self::NestingWellFoundedness => {
				"Containment is well-founded: no Container contains itself through containment links."
			},

			Self::NestingSubtreeMeasurement => {
				"Subtree depth and size are measured in Containers."
			},

			Self::NestingSingleMembersView => {
				"One owner derives the Members/Children view."
			},

			Self::NestingMostNestableContainer => {
				"Container is the most nestable type; Atom is a Container with no child Containers."
			},

			Self::AlembicSemanticPreservation => {
				"Every alembic flow preserves semantics across travel with a non-empty witness."
			},

			Self::AlembicCanonicalRestatement => {
				"Every touched file/type/flow is restated in canonical Container/Carrier/Ontology terms."
			},

			Self::AlembicReuseMaximality => {
				"A generalized type/framework travels through reuse links to every realization in its context."
			},

			Self::AlembicGeneticDistanceMinimality => {
				"Superseded copies and shims are consolidated or deleted in the same change; remaining divergence is named by follow-ups."
			},

			Self::AlembicConsolidationMonotonicity => {
				"Consolidation and deletion entries are recorded on the flow and never empty."
			},

			Self::AlembicBenchmarkMeasurability => {
				"Travel and genetic distance are measured in valid ContainerRatio/ContainerMeasure units with closed dimensions."
			},

			Self::AlembicFollowUpCompleteness => {
				"Every unfinished flow names shared follow-up tasks, never hidden remaining work."
			},

			Self::AlembicEquivalenceCertificate => {
				"Every preserved flow projects to an equivalence row with a witness and certificate identity."
			},
		}
	}
}

/// Law row body fields.
pub mod LawFields {
	/// One law row body: law kind, whether it holds and the witness or
	/// violation detail.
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
		/// Closed law kind.
		pub Law: super::LawKind::Enum,
		/// Whether the law holds for the witnessed subject.
		pub Holds: bool,
		/// Witness or violation detail.
		pub Witness: String,
	}
}
crate::Define_Container_Kind!(LawSubject, "Law", LawFields::Struct);
/// Typed law row: `LawRow = Container<LawSubject>`.
pub type LawRow = crate::Container<LawSubject>;

/// One violated law with its closed kind and detail.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LawViolation {
	/// Violated law kind.
	pub Law: LawKind::Enum,
	/// Violation detail.
	pub Detail: String,
}
impl LawViolation {
	/// Builds one violation.
	pub fn New(Law: LawKind::Enum, Detail: impl Into<String>) -> Self {
		Self { Law, Detail: Detail.into() }
	}
	/// Canonical law code.
	pub fn As_Str(&self) -> &'static str { self.Law.As_Str() }
	/// Canonical law statement.
	pub fn Statement(&self) -> &'static str { self.Law.Statement() }
}
impl std::fmt::Display for LawViolation {
	fn fmt(&self, Formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
		write!(
			Formatter,
			"law {} ({}): {}",
			self.Law.As_Str(),
			self.Law.Name(),
			self.Detail
		)
	}
}
impl std::error::Error for LawViolation {}

/// Builds one law row that holds with its witness.
pub fn Hold_Law(Law: LawKind::Enum, Witness: &str) -> LawRow {
	LawRow::From_Body(
		format!("Law:{}", Law.As_Str()),
		LawFields::Struct { Law, Holds: true, Witness: Witness.to_string() },
	)
}
/// Builds one law row that is violated with its detail.
pub fn Violate_Law(Law: LawKind::Enum, Detail: &str) -> LawRow {
	LawRow::From_Body(
		format!("Law:{}", Law.As_Str()),
		LawFields::Struct { Law, Holds: false, Witness: Detail.to_string() },
	)
}
/// Refuses a violated law and returns the holding row for a witnessed law.
pub fn Evaluate_Law(
	Law: LawKind::Enum,
	Holds: bool,
	Witness: &str,
) -> Result<LawRow, LawViolation> {
	if Holds {
		Ok(Hold_Law(Law, Witness))
	} else {
		Err(LawViolation::New(Law, Witness))
	}
}
/// Reports every violated law row and every row that fails Container
/// validation.
pub fn Evaluate_Law_Rows(Rows: &[LawRow]) -> Vec<LawViolation> {
	let mut Out: Vec<LawViolation> = Vec::new();
	for Row in Rows {
		if let Err(Why) = Row.Validate() {
			Out.push(LawViolation::New(Row.Body.Law, Why));
			continue;
		}
		if !Row.Body.Holds {
			Out.push(LawViolation::New(Row.Body.Law, Row.Body.Witness.clone()));
		}
	}
	Out
}
/// Coverage of held laws over the closed law count: distinct held laws / all
/// laws.
pub fn Law_Coverage(
	Rows: &[LawRow],
) -> Result<crate::ContainerCoverage, crate::ContainerMeasureError> {
	let mut Seen: Vec<LawKind::Enum> = Vec::new();
	for Row in Rows {
		if Row.Body.Holds
			&& Row.Validate().is_ok()
			&& !Seen.contains(&Row.Body.Law)
		{
			Seen.push(Row.Body.Law);
		}
	}
	crate::New_Coverage(
		"Law:Coverage",
		crate::ContainerCount::New(Seen.len() as u64),
		crate::ContainerCount::New(LawKind::Enum::ALL.len() as u64),
	)
}
