//! # LibraryStore::Test::Derived::type_descriptor_round_trip: TypeDescriptor rows persist and project TypeRegistry/TypeGraph
//!
//! ## Contract
//!
//! - `Derived::Ontology::Rows` MUST project canonical TypeDescriptor containers
//!   into declared `Kind::TypeDescriptor` derived rows carrying every canonical
//!   Container slot (`NoticeID`, Status, Authority, Rule, Origin, Measure,
//!   Context, typed `Facets.<Name>` columns) and the declared Body columns
//!   (`TypeID`, `Name`, `Family`, `Category`, `MetaType`, `Roles`,
//!   `Capabilities`, `Parents`, `Aliases`, `Fields`, `Slots`, `Relations`,
//!   `Module`, `Source`).
//! - `Registry_From_Rows`/`Graph_From_Rows` MUST derive the typed TypeRegistry
//!   and TypeGraph read models from the canonical rows;
//!   `Publish`/`Read`/`Read_Graph`/ `Validate` MUST run the descriptor,
//!   registry and graph laws on the persisted rows and refuse
//!   family/category/meta inconsistency, unresolved targets, cycles, duplicate
//!   TypeIDs, unknown closed labels, key/TypeID mismatch and malformed typed
//!   field/slot/relation encodings.
//! - Published rows MUST project to `Store::Knowledge::Carrier` Container/facet
//!   rows through `Knowledge::Carrier::Project`; publishing an empty registry
//!   clears the persisted kind.
//!
//! ## Limits
//! - Scratch store only; one positive round trip plus negative controls.

#[test]
fn Fn() {
	let Store = Scratch("derived-type-descriptor");

	let Source_Digest = "a".repeat(64);

	let Registry = Good_Registry(Source_Digest.as_str());

	let Rows = Ontology::Rows(&Registry, Source_Digest.as_str());

	assert_eq!(Rows.len(), 2);

	for Row in &Rows {
		Schema::Validate::Fn(Row).expect("declared TypeDescriptor schema");

		Row.Validate().expect("canonical Container row validates");
	}

	let Container_Row = Rows
		.iter()
		.find(|Row| Row.Key == "Type:Container")
		.expect("container row");

	assert_eq!(Container_Row.Column_Text("NoticeID"), "Type:Container");

	assert_eq!(Container_Row.Column_Text("Status"), "Verified");

	assert_eq!(Container_Row.Column_Text("Authority"), "test-authority");

	assert_eq!(Container_Row.Column_Text("Rule.Policy"), "policy-core");

	assert_eq!(Container_Row.Column_Unsigned("Measure.Count"), 2);

	assert_eq!(Container_Row.Column_Text("Context.Scope"), "test-scope");

	assert_eq!(Container_Row.Column_Text("Facets.Metadata"), "core");

	assert_eq!(Container_Row.Column_Text("TypeID"), "Type:Container");

	assert_eq!(Container_Row.Column_Text("Family"), "Structure");

	assert_eq!(Container_Row.Column_Text("Category"), "Container");

	assert_eq!(Container_Row.Column_Text("MetaType"), "Structure");

	assert_eq!(Container_Row.Column_Text("Module"), "Test::Container");

	assert_eq!(Container_Row.Column_Text("Source"), "Test/Container.rs");

	assert_eq!(
		Container_Row.Column_List("Roles"),
		vec![String::from("Container")]
	);

	assert_eq!(Container_Row.Column_List("Parents"), Vec::<String>::new());

	assert_eq!(
		Container_Row.Column_List("Aliases"),
		vec![String::from("Container")]
	);

	assert_eq!(Container_Row.Column_List("Fields").len(), 1);

	assert_eq!(Container_Row.Column_List("Slots").len(), 1);

	let Restored = Ontology::Descriptor_From_Row(Container_Row)
		.expect("rebuilds descriptor");

	let Expected =
		Registry.Get(&String::from("Type:Container")).expect("registered");

	assert_eq!(&Restored, Expected);

	assert_eq!(
		Ontology::Registry_From_Rows(&Rows).expect("registry read model"),
		Registry
	);

	let Graph = Ontology::Graph_From_Rows(&Rows).expect("graph read model");

	assert_eq!(Graph, Registry.Graph());

	assert_eq!(Graph.Body.Descriptors.len(), 2);

	assert_eq!(Graph.Body.Relations.len(), 1);

	Ontology::Validate_Rows(&Rows).expect("canonical rows hold every law");

	// Publish, read back and validate the persisted rows.
	let Published =
		Ontology::Publish(&Store, &Registry, Source_Digest.as_str())
			.expect("publishes type descriptors");

	assert_eq!(Published, 2);

	assert_eq!(Ontology::Read(&Store).expect("reads registry"), Registry);

	assert_eq!(
		Ontology::Read_Graph(&Store).expect("reads graph"),
		Registry.Graph()
	);

	Ontology::Validate(&Store).expect("persisted rows hold every law");

	let Stored = Read::Fn(&Store, Kind::DerivedKindEnum::TypeDescriptor)
		.expect("stored rows");

	assert_eq!(Stored, Rows);

	// Published rows project to Knowledge Carrier Container/facet rows.
	let Outcome = Project::Fn(&Store).expect("projects carrier rows");

	assert!(Outcome.Containers >= 2);

	let Carriers = Carrier_Container::For_Kind(&Store, "TypeDescriptor")
		.expect("carrier rows");

	assert_eq!(Carriers.len(), 2);

	let Carrier_Row = Carriers
		.iter()
		.find(|Each| Each.ID == "Derived/TypeDescriptor/Type:Container")
		.expect("container carrier row");

	assert_eq!(Carrier_Row.Kind, "TypeDescriptor");

	assert_eq!(Carrier_Row.Facets.len(), 1);

	assert_eq!(Carrier_Row.Facets[0].Subject, Carrier_Row.ID);

	// Negative controls: laws run on persisted rows.
	let mut Bad_Category = Container_Row.clone();

	for Column in &mut Bad_Category.Values {
		if Column.Name == "Category" {
			Column.Value =
				Value::DerivedValueEnum::Text(String::from("Entity"));
		}
	}

	let Problem = Ontology::Validate_Rows(&[Bad_Category.clone()])
		.expect_err("category mismatch refused");

	assert!(
		Problem.contains("does not belong to family"),
		"problem was: {Problem}"
	);

	Replace::Fn(&Store, Kind::DerivedKindEnum::TypeDescriptor, &[Bad_Category])
		.expect("writes raw row");

	let Problem = Ontology::Read(&Store)
		.expect_err("persisted category mismatch refused");

	assert!(
		Problem.contains("does not belong to family"),
		"problem was: {Problem}"
	);

	Replace::Fn(&Store, Kind::DerivedKindEnum::TypeDescriptor, &Rows)
		.expect("restores valid rows");

	// Unresolved relation target is refused on rows and by publish without
	// writing.
	let Bad_Target = Bad_Target_Descriptor(Source_Digest.as_str());

	let Bad_Registry = TypeRegistry::From_Descriptors(vec![
		Container_Descriptor(Source_Digest.as_str()),
		Bad_Target,
	]);

	let Problem =
		Ontology::Publish(&Store, &Bad_Registry, Source_Digest.as_str())
			.expect_err("unresolved target refused");

	assert!(Problem.contains("does not resolve"), "problem was: {Problem}");

	assert_eq!(
		Ontology::Read(&Store).expect("prior rows stay valid"),
		Registry
	);

	let Bad_Target_Rows = Ontology::Rows(&Bad_Registry, Source_Digest.as_str());

	let Problem = Ontology::Validate_Rows(&Bad_Target_Rows)
		.expect_err("unresolved target rows refused");

	assert!(Problem.contains("does not resolve"), "problem was: {Problem}");

	// A cyclic parent hierarchy is refused on rows and by the persisted read
	// model.
	let Cycle = Cycle_Registry(Source_Digest.as_str());

	let Cycle_Rows = Ontology::Rows(&Cycle, Source_Digest.as_str());

	let Problem =
		Ontology::Validate_Rows(&Cycle_Rows).expect_err("cycle refused");

	assert!(Problem.contains("acyclic"), "problem was: {Problem}");

	Replace::Fn(&Store, Kind::DerivedKindEnum::TypeDescriptor, &Cycle_Rows)
		.expect("writes cyclic rows");

	let Problem = Ontology::Read(&Store).expect_err("persisted cycle refused");

	assert!(Problem.contains("acyclic"), "problem was: {Problem}");

	Replace::Fn(&Store, Kind::DerivedKindEnum::TypeDescriptor, &Rows)
		.expect("restores valid rows");

	// Unknown closed enum label, key/TypeID mismatch, duplicate TypeID and
	// malformed encoding.
	let mut Unknown_Family = Container_Row.clone();

	for Column in &mut Unknown_Family.Values {
		if Column.Name == "Family" {
			Column.Value =
				Value::DerivedValueEnum::Text(String::from("Widget"));
		}
	}

	let Problem = Ontology::Validate_Rows(&[Unknown_Family])
		.expect_err("unknown family refused");

	assert!(Problem.contains("unknown Family"), "problem was: {Problem}");

	let mut Key_Mismatch = Container_Row.clone();

	Key_Mismatch.Key = String::from("Type:Other");

	let Problem = Ontology::Validate_Rows(&[Key_Mismatch])
		.expect_err("key mismatch refused");

	assert!(
		Problem.contains("disagrees with TypeID"),
		"problem was: {Problem}"
	);

	let Problem = Ontology::Validate_Rows(&[
		Container_Row.clone(),
		Container_Row.clone(),
	])
	.expect_err("duplicate TypeID refused");

	assert!(Problem.contains("duplicate TypeID"), "problem was: {Problem}");

	let mut Malformed = Container_Row.clone();

	for Column in &mut Malformed.Values {
		if Column.Name == "Fields" {
			Column.Value =
				Value::DerivedValueEnum::TextList(vec![String::from("bad")]);
		}
	}

	let Problem = Ontology::Validate_Rows(&[Malformed])
		.expect_err("malformed field encoding refused");

	assert!(Problem.contains("type-descriptor"), "problem was: {Problem}");

	// Publishing an empty registry clears the persisted kind.
	assert_eq!(
		Ontology::Publish(&Store, &TypeRegistry::New(), Source_Digest.as_str())
			.expect("clears empty registry"),
		0
	);

	assert!(Ontology::Read(&Store).expect("empty registry").Is_Empty());

	Ontology::Validate(&Store).expect("empty registry validates");

	let _ = std::fs::remove_file(&Store);
}

fn Good_Registry(Source_Digest: &str) -> TypeRegistry {
	TypeRegistry::From_Descriptors(vec![
		Container_Descriptor(Source_Digest),
		Surface_Descriptor(Source_Digest),
	])
}

fn Origin(Source_Digest: &str) -> Carrier::OriginFields {
	Carrier::OriginFields {
		Generator: Ontology::Provenance.to_string(),

		Upstream_Digest: Source_Digest.to_string(),
		..Carrier::OriginFields::default()
	}
}

fn Metadata_Facets(TypeID: &str, Value: &str) -> Facets {
	let mut Facets = Facets::New();

	let ID = format!("{TypeID}/Metadata");

	Facets.Insert(Facet::From_Body(
		ID.clone(),
		FacetRow::Struct {
			ID,
			Facet: NoticeFacet::Enum::Metadata,
			Subject: TypeID.to_string(),
			Name: String::from("Metadata"),
			Value: Value.to_string(),
			Source: String::from("TypeDescriptor"),
			Provenance: Ontology::Provenance.to_string(),
			Weight: 1,
		},
	));

	Facets
}

fn Descriptor(
	TypeID: &str,

	Name: &str,

	Category: TypeCategory::Enum,

	Roles: Vec<TypeRole::Enum>,

	Capabilities: Vec<Capability::Enum>,

	Parents: Vec<String>,

	Aliases: Vec<String>,

	Fields: Vec<TypeField>,

	Slots: Vec<SlotDescriptor>,

	Relations: Vec<TypeRelationRow::Struct>,

	Module: &str,

	Source: &str,

	Source_Digest: &str,
) -> TypeDescriptor {
	let mut Descriptor = TypeDescriptor::From_Body(
		TypeID.to_string(),
		TypeDescriptorRow::Struct {
			TypeID: TypeID.to_string(),
			Name: Name.to_string(),
			Family: TypeFamily::Enum::Structure,
			Category,
			MetaType: MetaType::Enum::Structure,
			Roles,
			Capabilities,
			Parents,
			Aliases,
			Fields,
			Slots,
			Relations,
			Module: Module.to_string(),
			Source: Source.to_string(),
		},
	);

	Descriptor.Status = NoticeStatus::Enum::Verified;

	Descriptor.Authority = String::from("test-authority");

	Descriptor.Rule.Policy = String::from("policy-core");

	Descriptor.Origin = Origin(Source_Digest);

	Descriptor.Measure = Carrier::ContainerMeasure {
		Count: Carrier::ContainerCount::New(2),
		..Carrier::ContainerMeasure::default()
	};

	Descriptor.Context.Scope = String::from("test-scope");

	Descriptor.Facets = Metadata_Facets(TypeID, "core");

	Descriptor
}

fn Container_Descriptor(Source_Digest: &str) -> TypeDescriptor {
	Descriptor(
		"Type:Container",
		"Container",
		TypeCategory::Enum::Container,
		vec![TypeRole::Enum::Container],
		vec![
			Capability::Enum::Contain,
			Capability::Enum::Store,
			Capability::Enum::Organize,
			Capability::Enum::Separate,
		],
		Vec::new(),
		vec![String::from("Container")],
		vec![TypeField {
			Name: String::from("Body"),
			Type: String::from("TypeDescriptorRow"),
			Role: TypeRole::Enum::Contained,
			Required: true,
			Cardinality: 1,
			Facet: NoticeFacet::Enum::Metadata,
		}],
		vec![SlotDescriptor {
			Slot: Slot::Enum::Body,
			Type: String::from("Derived.Body"),
			Required: true,
			Cardinality: 1,
			Facet: NoticeFacet::Enum::Metadata,
		}],
		Vec::new(),
		"Test::Container",
		"Test/Container.rs",
		Source_Digest,
	)
}

fn Surface_Descriptor(Source_Digest: &str) -> TypeDescriptor {
	Descriptor(
		"Type:Surface",
		"Surface",
		TypeCategory::Enum::Schema,
		vec![TypeRole::Enum::Container, TypeRole::Enum::Subject],
		vec![Capability::Enum::Contain, Capability::Enum::Observe],
		vec![String::from("Type:Container")],
		vec![String::from("SurfaceDescriptor")],
		vec![TypeField {
			Name: String::from(
				"Weird|Field:Name with delimiters and \u{1f} more",
			),
			Type: String::from("String:Type"),
			Role: TypeRole::Enum::Subject,
			Required: false,
			Cardinality: 0,
			Facet: NoticeFacet::Enum::Identity,
		}],
		vec![SlotDescriptor {
			Slot: Slot::Enum::Identity,
			Type: String::from("NoticeID"),
			Required: true,
			Cardinality: 1,
			Facet: NoticeFacet::Enum::Identity,
		}],
		vec![TypeRelationRow::Struct {
			Source: String::from("Type:Surface"),
			Target: String::from("Type:Container"),
			Relation: TypeRelation::Enum::References,
			Label: String::from("label:with|delimiters\u{1f}and more"),
			Role: TypeRole::Enum::Observer,
			Cardinality: 7,
			Required: true,
		}],
		"Test::Surface",
		"Test/Surface.rs",
		Source_Digest,
	)
}

fn Bad_Target_Descriptor(Source_Digest: &str) -> TypeDescriptor {
	let mut Descriptor = Surface_Descriptor(Source_Digest);

	Descriptor.Body.Relations = vec![TypeRelationRow::Struct {
		Source: String::from("Type:Surface"),

		Target: String::from("Type:Missing"),

		Relation: TypeRelation::Enum::References,

		Label: String::from("missing"),

		Role: TypeRole::Enum::Observer,

		Cardinality: 1,

		Required: true,
	}];

	Descriptor
}

fn Cycle_Registry(Source_Digest: &str) -> TypeRegistry {
	let A = Descriptor(
		"Type:A",
		"A",
		TypeCategory::Enum::Container,
		vec![TypeRole::Enum::Container],
		vec![Capability::Enum::Contain],
		vec![String::from("Type:B")],
		Vec::new(),
		Vec::new(),
		Vec::new(),
		Vec::new(),
		"Test::A",
		"Test/A.rs",
		Source_Digest,
	);

	let B = Descriptor(
		"Type:B",
		"B",
		TypeCategory::Enum::Container,
		vec![TypeRole::Enum::Container],
		vec![Capability::Enum::Contain],
		vec![String::from("Type:A")],
		Vec::new(),
		Vec::new(),
		Vec::new(),
		Vec::new(),
		"Test::B",
		"Test/B.rs",
		Source_Digest,
	);

	let mut A = A;

	let mut B = B;

	A.Body.Parents = vec![String::from("Type:B")];

	B.Body.Parents = vec![String::from("Type:A")];

	TypeRegistry::From_Descriptors(vec![A, B])
}

use Carrier::{
	Facet,
	FacetRow,
	Facets,
	NoticeFacet,
	NoticeStatus,
	Ontology::{
		Capabilities::Capability,
		Classification::{MetaType, TypeCategory, TypeFamily, TypeRole},
		Descriptor::{
			Slot,
			SlotDescriptor,
			TypeDescriptor,
			TypeDescriptorRow,
			TypeField,
		},
		Registry::TypeRegistry,
		Relations::{TypeRelation, TypeRelationRow},
	},
};
use LibraryStore::{
	Derived::{Kind, Ontology, Read, Replace, Row, Schema, Value},
	Knowledge::Carrier::{Container as Carrier_Container, Project},
};

use crate::Support::Shared::Scratch::Fn as Scratch;
