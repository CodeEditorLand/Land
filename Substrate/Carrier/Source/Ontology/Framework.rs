//! # Carrier::Ontology::Framework: canonical FrameworkDescriptor Container row and procedural register
//!
//! ## Contract
//!
//! - `FrameworkStatus::Enum` is the closed framework lifecycle family
//!   (Proposed, Accepted, Implemented, Deprecated, Rejected) with
//!   ALL/As_Str/From_Str through `Define_Closed_Module!`.
//! - `FrameworkDescriptor = Container<FrameworkDescriptorKind>` is the ONE row
//!   for every canonical framework/extension/optimization entry: typed slots
//!   `Name`, `Rationale`, `Owner`, `Consumers`, `MigrationPlan`,
//!   `AcceptanceCriteria`, `Status` and `Relations` (`TypeRelationRow` rows
//!   carrying Link<R> markers: Implements, Provides, Requires, Generates,
//!   DependsOn). No HashMap<String,String>, no JSON, no second register table.
//! - `Seed_Names` is the closed required-concept list; `Seed_Descriptors()`
//!   builds the full procedural register (required concepts +
//!   framework/extension entries + optimization/overkill entries) from this one
//!   owner. `Validate_Register` checks unique names, closed status, non-empty
//!   owner/consumers/migration/acceptance, valid owner/consumer references,
//!   resolved relation targets and coverage of every required concept.
//! - Maintain `CodegenFramework` renders the human-readable register from
//!   `Seed_Descriptors()`; the `framework-register` validator re-runs
//!   `Validate_Register` over the seed and checks the rendered register
//!   matches.
//!
//! ## Limits
//!
//! - Declaration, seed rows and validation only; Maintain emits the register
//!   document and gates enforce coverage, single ownership and reference
//!   validity.

crate::Define_Closed_Module!(
	FrameworkStatus,
	Default = Proposed,
	Proposed,
	Accepted,
	Implemented,
	Deprecated,
	Rejected
);

/// Typed body row of one `FrameworkDescriptor` Container.
pub mod FrameworkDescriptorRow {
	/// One framework descriptor row with typed slots only.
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
		/// Canonical framework name (unique).
		pub Name: String,

		/// Why the framework exists and what it generalizes.
		pub Rationale: String,

		/// Owning crate/module path.
		pub Owner: String,

		/// Canonical consumers of the framework.
		pub Consumers: Vec<String>,

		/// Portable migration plan from superseded copies to this owner.
		pub MigrationPlan: String,

		/// Acceptance criteria the framework satisfies.
		pub AcceptanceCriteria: String,

		/// Closed framework lifecycle status.
		pub Status: super::FrameworkStatus::Enum,

		/// Typed relations via Link<R> markers
		/// (Implements/Provides/Requires/Generates/DependsOn).
		pub Relations: Vec<crate::Ontology::Relations::TypeRelationRow::Struct>,
	}
}

/// Kind of the canonical `FrameworkDescriptor =
/// Container<FrameworkDescriptorKind>` row.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FrameworkDescriptorKind;

impl crate::Kind for FrameworkDescriptorKind {
	type Body = FrameworkDescriptorRow::Struct;

	type Status = crate::NoticeStatus::Enum;

	type Authority = String;

	type Rule = crate::RuleFields;

	type Origin = crate::OriginFields;

	type Measure = crate::ContainerMeasure;

	type Context = crate::ContextFields;

	type Link = crate::LinkFields;

	type Ability = crate::AbilityFields;

	type View = crate::ViewFields;

	type Store = crate::StoreFields;

	type Layout = crate::LayoutFields;

	type Wire = crate::WireFields;

	type Shape = crate::ShapeFields;

	type Channel = crate::Channel;

	type Facets = crate::NoFacets;

	const Name: &'static str = "FrameworkDescriptor";

	fn Validate(Body: &Self::Body) -> Result<(), String> {
		if Body.Name.is_empty()
			|| Body.Owner.is_empty()
			|| Body.Rationale.is_empty()
			|| Body.MigrationPlan.is_empty()
			|| Body.AcceptanceCriteria.is_empty()
		{
			return Err(String::from(
				"framework descriptor has an empty required slot",
			));
		}

		Ok(())
	}
}

/// Canonical framework descriptor: `Container<FrameworkDescriptorKind>`.
pub type FrameworkDescriptor = crate::Container<FrameworkDescriptorKind>;

impl FrameworkDescriptor {
	/// Builds one descriptor from its required typed slots.
	pub fn New(
		Name: &str,
		Rationale: &str,
		Owner: &str,
		MigrationPlan: &str,
		AcceptanceCriteria: &str,
		Status: FrameworkStatus::Enum,
	) -> Self {
		Self::From_Body(
			String::from(Name),
			FrameworkDescriptorRow::Struct {
				Name: String::from(Name),
				Rationale: String::from(Rationale),
				Owner: String::from(Owner),
				Consumers: Vec::new(),
				MigrationPlan: String::from(MigrationPlan),
				AcceptanceCriteria: String::from(AcceptanceCriteria),
				Status,
				Relations: Vec::new(),
			},
		)
	}

	/// Adds one canonical consumer when absent.
	pub fn With_Consumer(mut self, Consumer: &str) -> Self {
		if !self.Body.Consumers.iter().any(|Each| Each == Consumer) {
			self.Body.Consumers.push(String::from(Consumer));
		}

		self
	}

	/// Adds one typed relation row (filling Source with this descriptor's name
	/// when empty).
	pub fn With_Relation(
		mut self,
		mut Relation: crate::Ontology::Relations::TypeRelationRow::Struct,
	) -> Self {
		if Relation.Source.is_empty() {
			Relation.Source = self.Body.Name.clone();
		}

		self.Body.Relations.push(Relation);

		self
	}

	/// Adds one typed relation row toward another framework name with the given
	/// Link<R> marker.
	pub fn Relate(
		self,
		Target: &str,
		Relation: crate::RelationKind::Enum,
	) -> Self {
		self.With_Relation(Relation_Row(Target, Relation))
	}
}

/// Builds one typed relation row toward a framework name (Source is filled by
/// `With_Relation`).
pub fn Relation_Row(
	Target: &str,
	Relation: crate::RelationKind::Enum,
) -> crate::Ontology::Relations::TypeRelationRow::Struct {
	crate::Ontology::Relations::TypeRelationRow::Struct {
		Source: String::new(),
		Target: String::from(Target),
		Relation,
		Label: String::new(),
		..Default::default()
	}
}

/// Canonical owner roots accepted by `Validate_Register`; an Owner must equal
/// one or be nested under it.
pub const Owner_Roots: [&str; 29] = [
	"Substrate/Carrier",
	"Substrate/Hosted",
	"Substrate/Store",
	"Substrate/Reactor",
	"Substrate/Compositional",
	"Substrate/Constructive",
	"Substrate/Tabular",
	"Substrate/Fact",
	"Substrate/Projective",
	"Substrate/Kernel",
	"Element/Common",
	"Element/Maintain",
	"Element/Rest",
	"Element/Mountain",
	"Element/Wind",
	"Element/Cocoon",
	"Element/Sky",
	"Element/Water",
	"Element/Vine",
	"Element/Air",
	"Element/Cache",
	"Element/Echo",
	"Element/Exchange",
	"Element/Grove",
	"Element/Mist",
	"Element/SideCar",
	"Element/Worker",
	"TelemetryStack",
	"Documentation",
];

/// Canonical consumer references accepted by `Validate_Register`.
pub const Consumer_Roots: [&str; 24] = [
	"Substrate",
	"Element/Common",
	"Element/Maintain",
	"Element/Rest",
	"Element/Mountain",
	"Element/Wind",
	"Element/Cocoon",
	"Element/Sky",
	"Element/Water",
	"Element/Vine",
	"Element/Air",
	"Element/Cache",
	"Element/Echo",
	"Element/Exchange",
	"Element/Grove",
	"Element/Mist",
	"Element/SideCar",
	"Element/Worker",
	"Documentation",
	"TelemetryStack",
	"Maintain",
	"Common",
	"Rest",
	"All",
];

/// The required canonical framework concepts every register covers.
pub const Seed_Names: [&str; 10] = [
	"Carrier",
	"Container",
	"Ontology",
	"Measurement",
	"Placeholder",
	"Law",
	"Term",
	"Connector",
	"Projection",
	"SelfSolution",
];

/// Builds the procedural framework register rows: the ten required concepts,
/// the task-46 framework/extension entries and the task-79/task-85
/// optimization/overkill entries.
pub fn Seed_Descriptors() -> Vec<FrameworkDescriptor> {
	let Consumers =
		["Substrate", "Element/Common", "Element/Maintain", "Element/Rest"];

	let mut Rows: Vec<FrameworkDescriptor> = Vec::new();

	// Required canonical framework concepts (one row each, all Implemented).
	let Required: [(&str, &str, &str, &[(&str, crate::RelationKind::Enum)]);
		10] = [
		(
			"Carrier",
			"Typed semantic carrier family Carrier<S: Sort> indexing Schema/Value/Entity/Ref/Graph/Quantity/Operation/Effect/Process/Universe and Entity = Container/Notice | Link | Facet | Channel | Placeholder | Atom.",
			"Substrate/Carrier",
			&[("Ontology", crate::RelationKind::Enum::Provides)],
		),
		(
			"Container",
			"Universal record/container constructor Container<Subject: Kind> with Notice/Row/Item aliases, typed slots and Link/Facet/Channel/Placeholder entities.",
			"Substrate/Carrier/Source/ContainerSchema.rs",
			&[("Carrier", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Ontology",
			"Canonical Type Ontology classification layer TypeDescriptor/TypeRegistry/TypeGraph/TypeRelation/TypeFamily/TypeCategory/TypeRole/Capability and typed migration manifest inside Carrier.",
			"Substrate/Carrier/Source/Ontology",
			&[("Container", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Measurement",
			"Container unit algebra ContainerMeasure/ContainerCount/ContainerWeight/ContainerRatio/ContainerDimension and measurement row laws with validated constructors.",
			"Substrate/Carrier/Source/MeasureRowModel.rs",
			&[("Container", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Placeholder",
			"Typed absence-law hole Placeholder<Container, Notice> with closed PlaceholderState and resolution/fallback slots.",
			"Substrate/Carrier/Source/PlaceholderModel.rs",
			&[("Container", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Law",
			"Closed algebra law registry LawFamily/LawKind/LawRow/LawViolation over C1-C6, L1-L14 and N1-N8 with coverage rows.",
			"Substrate/Carrier/Source/LawModel.rs",
			&[("Ontology", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Term",
			"Term/Morphism syntax algebra with Interpret/Reify/TermEffect/TermRewrite/TermProof mapping Term syntax to Carrier semantics.",
			"Substrate/Carrier/Source/TermModel.rs",
			&[("Carrier", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Connector",
			"Connector descriptor Container<ConnectorSubject> and closed ConnectorKind for relation/transport/channel/protocol/projection/generator/validator/resolver connectors.",
			"Substrate/Carrier/Source/ConnectorModel.rs",
			&[("Container", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"Projection",
			"Typed projections from canonical rows to Rust/TypeScript/DTO/dispatch/gate/catalog/documentation outputs with digest-keyed write-if-changed emitters.",
			"Substrate/Carrier/Source/ConnectorModel.rs",
			&[("Connector", crate::RelationKind::Enum::DependsOn)],
		),
		(
			"SelfSolution",
			"Self-solution System/SystemDescriptor/Realization/FixedPoint/Equivalence/Parity/Conformance/Certificate/Evidence/Scope register with fixed-point and parity laws.",
			"Substrate/Carrier/Source/Ontology/SelfSolution",
			&[
				("Ontology", crate::RelationKind::Enum::DependsOn),
				("Projection", crate::RelationKind::Enum::DependsOn),
				("Law", crate::RelationKind::Enum::DependsOn),
				("Measurement", crate::RelationKind::Enum::DependsOn),
			],
		),
	];

	for (Name, Rationale, Owner, Relations) in Required {
		let mut Row = FrameworkDescriptor::New(
			Name,
			Rationale,
			Owner,
			"Superseded copies migrate to the single canonical owner; no parallel table or shim remains.",
			"Owner exports the concept, consumers import it, and the framework-register validator verifies one owner per concept.",
			FrameworkStatus::Enum::Implemented,
		);

		for Consumer in Consumers {
			Row = Row.With_Consumer(Consumer);
		}

		for (Target, Relation) in Relations {
			Row = Row.Relate(Target, *Relation);
		}

		Rows.push(Row);
	}

	// Framework/extension register entries folded from task-46.
	let Extensions: [(
		&str,
		&str,
		&str,
		&[&str],
		FrameworkStatus::Enum,
		&[(&str, crate::RelationKind::Enum)],
	); 11] = [
		(
			"CarrierContainerCore",
			"Carrier/Container/Sort/Entity/Kind/Link/Facet/Channel/Placeholder/Universe/Nest/Atom core shared by every crate; Common::Notice re-exports it and adds domain subjects.",
			"Substrate/Carrier",
			&[
				"Substrate",
				"Element/Common",
				"Element/Maintain",
				"Element/Rest",
			],
			FrameworkStatus::Enum::Implemented,
			&[("Container", crate::RelationKind::Enum::Provides)],
		),
		(
			"CanonicalTypeOntologyLayer",
			"TypeDescriptor/TypeRegistry/TypeGraph/TypeRelation ontology layer and migration manifest inside Carrier, re-exported by Carrier root and Common::Notice.",
			"Substrate/Carrier/Source/Ontology",
			&["Substrate", "Element/Common", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Ontology", crate::RelationKind::Enum::Provides)],
		),
		(
			"MeasurementRowAlgebra",
			"Canonical ContainerCoverage/Fulfillment/Impact/Progress/Capacity/Budget/Quota/Cost/ScoreRow/Measurement rows and Validate_Measurement_Algebra laws.",
			"Substrate/Carrier/Source/MeasureRowModel.rs",
			&["Substrate", "Element/Common", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Measurement", crate::RelationKind::Enum::Provides)],
		),
		(
			"AlgebraLawRegistry",
			"Canonical LawKind/LawRow/LawViolation owner with Hold_Law/Violate_Law/Evaluate_Law/Evaluate_Law_Rows/Law_Coverage consumers.",
			"Substrate/Carrier/Source/LawModel.rs",
			&["Substrate", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Law", crate::RelationKind::Enum::Provides)],
		),
		(
			"TermMorphismAlgebra",
			"Term syntax (Record/Rel/Facet/Channel/Hole/Atom/Abs/Apply/Pair/Product/Coproduct/Quote/Reflect/Effect/Rewrite/Proof), Interpret, Reify_Entity, Round_Trip and Morphism trait.",
			"Substrate/Carrier/Source/TermModel.rs",
			&["Substrate", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Term", crate::RelationKind::Enum::Provides)],
		),
		(
			"ConnectorProjectionDescriptors",
			"Connector/Projection descriptors and closed ConnectorKind/ProjectionKind with Boundary owned by Hosted::Boundary::Descriptor.",
			"Substrate/Carrier/Source/ConnectorModel.rs",
			&["Substrate", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[
				("Connector", crate::RelationKind::Enum::Provides),
				("Projection", crate::RelationKind::Enum::Provides),
			],
		),
		(
			"TelemetryStackDirectory",
			"Root telemetry compose directory renamed Container/ to TelemetryStack/ with Maintain TelemetryStack crate, CLI verb and path consumers.",
			"TelemetryStack",
			&["Element/Maintain"],
			FrameworkStatus::Enum::Accepted,
			&[("Container", crate::RelationKind::Enum::MapsTo)],
		),
		(
			"FrameworkDescriptorRegister",
			"Typed FrameworkDescriptor procedural register with Seed_Descriptors rows, Validate_Register laws, CodegenFramework register renderer and framework-register validator.",
			"Substrate/Carrier/Source/Ontology/Framework.rs",
			&[
				"Substrate",
				"Element/Common",
				"Element/Maintain",
				"Documentation",
			],
			FrameworkStatus::Enum::Implemented,
			&[
				("Ontology", crate::RelationKind::Enum::Provides),
				("Projection", crate::RelationKind::Enum::Requires),
			],
		),
		(
			"SelfSolutionFramework",
			"Self-solution register System/SystemDescriptor/Realization/Projection/Solve/Realize/VerifyFixedPoint/FixedPoint/Equivalence/Parity/Conformance/Certificate/Evidence/Scope.",
			"Substrate/Carrier/Source/Ontology/SelfSolution",
			&["Substrate", "Element/Common", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("SelfSolution", crate::RelationKind::Enum::Provides)],
		),
		(
			"AbsenceLawGate",
			"Absence-law gate (L7): realized Link targets resolve to existing EntityID, Placeholder Expected/ExpectedContainer/Resolution are non-empty and no null Link target exists.",
			"Element/Maintain/Configuration/Source/Validate/Check/Container_Placeholder.rs",
			&["Element/Maintain"],
			FrameworkStatus::Enum::Accepted,
			&[
				("Placeholder", crate::RelationKind::Enum::Requires),
				("Law", crate::RelationKind::Enum::Requires),
			],
		),
		(
			"AdHocCounterGate",
			"Ad-hoc non-Container counter gate: measurement/count/coverage/impact/capacity/budget row structs outside the canonical measurement owner use ContainerCount/ContainerMeasure, never raw usize/u64 fields.",
			"Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs",
			&["Element/Maintain"],
			FrameworkStatus::Enum::Accepted,
			&[
				("Measurement", crate::RelationKind::Enum::Requires),
				("Law", crate::RelationKind::Enum::Requires),
			],
		),
	];

	for (Name, Rationale, Owner, Row_Consumers, Status, Relations) in Extensions
	{
		let mut Row = FrameworkDescriptor::New(
			Name,
			Rationale,
			Owner,
			"Superseded copies migrate to the single canonical owner; no parallel table or shim remains.",
			"Owner exports the concept, consumers import it, and the framework-register validator verifies one owner per concept.",
			Status,
		);

		for Consumer in Row_Consumers {
			Row = Row.With_Consumer(Consumer);
		}

		for (Target, Relation) in Relations {
			Row = Row.Relate(Target, *Relation);
		}

		Rows.push(Row);
	}

	// Optimization/overkill register entries folded from task-79 and task-85.
	let Optimizations: [(
		&str,
		&str,
		&str,
		&[&str],
		FrameworkStatus::Enum,
		&[(&str, crate::RelationKind::Enum)],
	); 11] = [
		(
			"MeasurementConstructionLaws",
			"O1: measurement law enforcement at construction through validated New_Coverage/New_Fulfillment/New_Impact/New_Progress/New_Capacity/New_Budget/New_Quota/New_Cost/New_Score_Row/New_Measurement constructors so invalid rows are unrepresentable.",
			"Substrate/Carrier/Source/MeasureRowModel.rs",
			&["Substrate", "Element/Common", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[
				("Measurement", crate::RelationKind::Enum::Provides),
				("Law", crate::RelationKind::Enum::Provides),
			],
		),
		(
			"ClosedLawKindSource",
			"O2: closed LawKind enum as the single law source with zero parallel tables and Law_Coverage reusing ContainerCoverage.",
			"Substrate/Carrier/Source/LawModel.rs",
			&["Substrate", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Law", crate::RelationKind::Enum::Provides)],
		),
		(
			"TermInterpretationOption",
			"O3: Term interpretation Option-based with no allocation for open terms and Reify_Interpret round trip for closed terms.",
			"Substrate/Carrier/Source/TermModel.rs",
			&["Substrate", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Term", crate::RelationKind::Enum::Provides)],
		),
		(
			"SharedMeasurementRowBody",
			"O4: SchemaModel shared MeasurementRowFields body with typed Container rows (compact, one body).",
			"Substrate/Carrier/Source/SchemaModel.rs",
			&["Substrate", "Element/Common"],
			FrameworkStatus::Enum::Implemented,
			&[("Measurement", crate::RelationKind::Enum::Provides)],
		),
		(
			"ContainerRowKindMacros",
			"O5: ContainerRow constructor and Define_Container_Kind!/Define_Notice_Kind!/Define_Closed_Module!/Define_Closed_Enum! macros as compile-time folds.",
			"Substrate/Carrier/Source/ContainerSchema.rs",
			&["Substrate", "Element/Common", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Container", crate::RelationKind::Enum::Provides)],
		),
		(
			"CanonicalGateMeasurementRows",
			"O6: Container_Measurement gate consumes canonical ContainerMeasurement rows and typed measurement algebra instead of a stringly MeasurementRow struct and local ratio/impact/allowance algebra.",
			"Element/Maintain/Configuration/Source/Validate/Check/Container_Measurement.rs",
			&["Element/Maintain"],
			FrameworkStatus::Enum::Accepted,
			&[("Measurement", crate::RelationKind::Enum::Requires)],
		),
		(
			"CanonicalReexportDetection",
			"O7: Container_Measurement/Container_Catalog gates count Common::Notice `pub use Carrier::*;` as a canonical re-export and parse closed ContainerDimension labels from the enum body instead of lexical Any_Contains checks.",
			"Element/Maintain/Configuration/Source/Validate/Check/Container_Catalog.rs",
			&["Element/Maintain"],
			FrameworkStatus::Enum::Accepted,
			&[("Ontology", crate::RelationKind::Enum::Requires)],
		),
		(
			"LawViolationReporting",
			"Law violations reported as LawViolation rows from Carrier::LawModel (Hold_Law/Violate_Law/Evaluate_Law_Rows/Law_Coverage) with negative controls kept as type-system behavior tests.",
			"Substrate/Carrier/Source/LawModel.rs",
			&["Substrate", "Element/Maintain"],
			FrameworkStatus::Enum::Implemented,
			&[("Law", crate::RelationKind::Enum::Provides)],
		),
		(
			"FrameworkRegisterProjection",
			"Maintain CodegenFramework renders Documentation/GitHub/FrameworkRegister.md from Seed_Descriptors() through the shared pre-render cache and write-if-changed emitter, wired into Codegen::All and the generation ledger.",
			"Element/Maintain/CodegenFramework/Source/Framework.rs",
			&["Element/Maintain", "Documentation"],
			FrameworkStatus::Enum::Implemented,
			&[
				("Projection", crate::RelationKind::Enum::Requires),
				(
					"FrameworkDescriptorRegister",
					crate::RelationKind::Enum::Requires,
				),
			],
		),
		(
			"AlembicReuse",
			"Alembic re-use directive: every touched file is re-modeled as the most general reusable Container/Carrier/Ontology construct, maximizing type travel and minimizing genetic distance/duplication measured in ContainerMeasure/ContainerRatio and TypeGraph/Equivalence/Parity/Conformance.",
			"Substrate/Carrier/Source/Ontology",
			&[
				"Substrate",
				"Element/Common",
				"Element/Maintain",
				"Element/Rest",
				"Element/Mountain",
				"Element/Wind",
				"Element/Cocoon",
				"Element/Sky",
				"Element/Water",
				"Element/Vine",
				"Element/Exchange",
				"All",
			],
			FrameworkStatus::Enum::Proposed,
			&[
				("Projection", crate::RelationKind::Enum::DependsOn),
				("Ontology", crate::RelationKind::Enum::DependsOn),
				("Measurement", crate::RelationKind::Enum::DependsOn),
			],
		),
		(
			"ClosedFamilyMacroMigration",
			"Every remaining hand-written closed family in Substrate/**, Element/** and TelemetryStack/** is declared through Carrier::Define_Closed_Module!/Define_Closed_Enum! with exact variant order, canonical labels, defaults and family-specific methods.",
			"Substrate/Carrier/Source/ClosedFamilyModel.rs",
			&[
				"Substrate",
				"Element/Common",
				"Element/Maintain",
				"Element/Mountain",
				"Element/Rest",
			],
			FrameworkStatus::Enum::Accepted,
			&[
				("Ontology", crate::RelationKind::Enum::Requires),
				("Container", crate::RelationKind::Enum::Requires),
			],
		),
	];

	for (Name, Rationale, Owner, Row_Consumers, Status, Relations) in
		Optimizations
	{
		let mut Row = FrameworkDescriptor::New(
			Name,
			Rationale,
			Owner,
			"Superseded copies migrate to the single canonical owner; no parallel table or shim remains.",
			"Owner exports the concept, consumers import it, and the framework-register validator verifies one owner per concept.",
			Status,
		);

		for Consumer in Row_Consumers {
			Row = Row.With_Consumer(Consumer);
		}

		for (Target, Relation) in Relations {
			Row = Row.Relate(Target, *Relation);
		}

		Rows.push(Row);
	}

	Rows
}

/// Validates one owner reference: non-empty and equal to or nested under a
/// canonical owner root.
pub fn Validate_Owner(Owner: &str) -> Result<(), String> {
	if Owner.is_empty() {
		return Err(String::from("framework owner reference is empty"));
	}

	if Owner_Roots
		.iter()
		.any(|Root| Owner == *Root || Owner.starts_with(&format!("{Root}/")))
	{
		return Ok(());
	}

	Err(format!(
		"framework owner reference `{Owner}` is not a canonical owner root"
	))
}

/// Validates one consumer reference: non-empty and a canonical consumer root.
pub fn Validate_Consumer(Consumer: &str) -> Result<(), String> {
	if Consumer.is_empty() {
		return Err(String::from("framework consumer reference is empty"));
	}

	if Consumer_Roots.contains(&Consumer) {
		return Ok(());
	}

	Err(format!(
		"framework consumer reference `{Consumer}` is not a canonical consumer root"
	))
}

/// Validates one framework register: unique names, closed status, valid
/// owner/consumer references, resolved relation targets, non-empty required
/// slots and coverage of every required concept.
pub fn Validate_Register(Rows: &[FrameworkDescriptor]) -> Result<(), String> {
	for (Index, Row) in Rows.iter().enumerate() {
		Row.Validate()?;

		if Rows
			.iter()
			.skip(Index + 1)
			.any(|Each| Each.Body.Name == Row.Body.Name)
		{
			return Err(format!("duplicate framework name {}", Row.Body.Name));
		}

		if Row.Body.Consumers.is_empty() {
			return Err(format!(
				"framework {} names no consumer",
				Row.Body.Name
			));
		}

		Validate_Owner(&Row.Body.Owner)?;

		for Consumer in &Row.Body.Consumers {
			Validate_Consumer(Consumer)?;
		}

		for Relation in &Row.Body.Relations {
			Relation.Validate()?;

			if Relation.Source != Row.Body.Name {
				return Err(format!(
					"framework {} relation source {} must equal the framework name",
					Row.Body.Name, Relation.Source
				));
			}

			if !Rows.iter().any(|Each| Each.Body.Name == Relation.Target) {
				return Err(format!(
					"framework {} relation target {} does not resolve to a framework row",
					Row.Body.Name, Relation.Target
				));
			}
		}
	}

	for Required in Seed_Names {
		if !Rows.iter().any(|Each| Each.Body.Name == Required) {
			return Err(format!(
				"framework register is missing required concept {Required}"
			));
		}
	}

	Ok(())
}

use crate::Kind;
