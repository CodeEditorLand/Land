//! # Carrier::Test: Container/Carrier algebra core laws L1-L14
//!
//! Behavior tests for the Carrier Container/Carrier algebra core (laws L1-L14
//! subset).
use super::*;

crate::Define_Container_Kind!(
	ProbeKind,
	"Probe",
	String,
	Columns = ["ID", "Body"]
);

#[test]
fn Container_Row_Roles_And_Slots_Round_Trip() {
	let Row = Container::<ProbeKind>::From_Body(
		String::from("probe:1"),
		String::from("body"),
	);

	assert_eq!(Row.Id(), "probe:1");

	assert_eq!(Row.Project(), "body");

	assert!(Row.Validate().is_ok());

	assert!(Row.Verify().is_ok());

	assert!(Row.Describe().contains("Probe:probe:1"));

	assert!(Row.Measure_Text().starts_with("container Probe:"));

	assert_eq!(ProbeKind::Columns(), &["ID", "Body"]);

	let Item: Notice<ProbeKind> = Row.clone();

	let Alias: Row<ProbeKind> = Item;

	let Role: crate::Item<ProbeKind> = Alias;

	assert_eq!(Role.NoticeID, "probe:1");
}

#[test]
fn Substrate_Kind_Markers_Register_Complete_Classification() {
	assert!(Ontology::Validate_Kind_Completeness().is_ok());

	let Registry = Ontology::Builtin_Registry();

	let Markers = Ontology::Kind_Markers();

	assert_eq!(Registry.Len(), Ontology::Builtin_Descriptors().len());

	for Marker in &Markers {
		let Descriptor =
			Registry.Get(&Marker.TypeID).expect("kind marker resolves");

		assert!(Descriptor.Has_Role(Ontology::TypeRole::Enum::Container));

		assert!(Descriptor.Has_Capability(Ontology::Capability::Enum::Contain));

		assert_eq!(Descriptor.Body.Module, Marker.Module);
	}

	let Record = Registry
		.Get(&String::from("Evidential::RecordKind"))
		.expect("record kind");

	assert!(Record.Body.Aliases.iter().any(|Each| Each == "Pulse::EntryKind"));

	let Factory = Registry
		.Get(&String::from("Factory::DeclarationKind"))
		.expect("factory declaration");

	let Lexical = Registry
		.Get(&String::from(
			"Lexical::Declare::Block::Declaration::DeclarationKind",
		))
		.expect("lexical declaration");

	assert_ne!(Factory.Body.TypeID, Lexical.Body.TypeID);

	assert!(Registry.Validate().is_ok());

	assert!(Registry.Graph().Validate().is_ok());
}

#[test]
fn Link_Relation_Markers_And_Link_New_Resolve() {
	let Edge: Link<Contains> = Link::<Contains>::New(
		String::from("parent"),
		String::from("child"),
		String::from("contains"),
	);

	assert_eq!(Edge.Source(), "parent");

	assert_eq!(Edge.Target(), "child");

	assert_eq!(Edge.Relation_Of(), RelationKind::Enum::Contains);

	assert_eq!(Edge.Body.From, "parent");

	assert_eq!(Edge.Relation, RelationKind::Enum::Contains);

	assert_eq!(Contains::Relation, RelationKind::Enum::Contains);

	assert_eq!(PartOf::Relation, RelationKind::Enum::PartOf);

	assert_eq!(Verifies::Relation, RelationKind::Enum::Verifies);

	assert_eq!(RefersTo::Relation, RelationKind::Enum::RefersTo);

	assert!(RelationKind::Enum::Contains.Is_Containment());

	assert!(!RelationKind::Enum::Verifies.Is_Containment());
}

#[test]
fn Facet_Collection_And_Facet_Relations_Stay_Typed() {
	let Row = Facet::From_Body(
		String::from("facet:metadata"),
		FacetRow::Struct {
			ID: String::from("facet:metadata"),
			Facet: NoticeFacet::Enum::Metadata,
			Subject: String::from("subject:1"),
			Name: String::from("Metadata"),
			Value: String::from("typed"),
			Source: String::from("test"),
			Provenance: String::from("test"),
			Weight: 1,
		},
	);

	let mut Collection = Facets::New();

	assert!(Collection.Is_Empty());

	Collection.Insert(Row);

	assert_eq!(Collection.Len(), 1);

	assert!(Collection.Get(NoticeFacet::Enum::Metadata).is_some());

	assert!(Collection.Validate().is_ok());

	assert_eq!(
		NoticeFacet::Enum::Metadata.Relation(),
		RelationKind::Enum::Contains
	);

	assert_eq!(
		NoticeFacet::Enum::Metadata.Inverse_Relation(),
		RelationKind::Enum::PartOf
	);
}

#[test]
fn Channel_Projects_Route_And_Delivery() {
	let ChannelRow = Channel {
		ChannelKind: ChannelKind::Enum::RequestResponse,

		ChannelID: String::from("channel:1"),

		Route: String::from("route:1"),

		Message: String::from("message:1"),
		..Default::default()
	};

	assert_eq!(ChannelRow.Route_Of().Route, "route:1");

	assert_eq!(ChannelRow.Delivery_Of().Message, "message:1");
}

#[test]
fn Members_Derive_From_Contains_And_PartOf_Links_Only() {
	let Links = vec![
		RelationRow::Struct {
			From: String::from("a"),

			To: String::from("b"),

			Relation: RelationKind::Enum::Contains,

			Label: String::new(),
		},
		RelationRow::Struct {
			From: String::from("c"),

			To: String::from("a"),

			Relation: RelationKind::Enum::PartOf,

			Label: String::new(),
		},
		RelationRow::Struct {
			From: String::from("a"),

			To: String::from("b"),

			Relation: RelationKind::Enum::Contains,

			Label: String::new(),
		},
	];

	let View = Members::Of("a", &Links);

	assert_eq!(View.Len(), 2);

	assert!(View.Contains("b"));

	assert!(View.Contains("c"));

	assert!(View.Validate().is_ok());

	let Graph = ContainerGraph {
		Containers: vec![
			ContainerRef::Resolved(String::from("a"), String::from("Probe")),
			ContainerRef::Resolved(String::from("b"), String::from("Probe")),
			ContainerRef::Resolved(String::from("c"), String::from("Probe")),
		],

		Links: Links.clone(),
	};

	assert!(Graph.Is_Acyclic());

	assert!(Graph.Validate().is_ok());

	assert_eq!(Graph.Members_Of("a"), View);

	assert_eq!(Graph.Children_Of("a"), View);
}

#[test]
fn Container_Graph_Rejects_Cycles_And_Missing_Endpoints() {
	let Cyclic = ContainerGraph {
		Containers: vec![
			ContainerRef::Resolved(String::from("a"), String::new()),
			ContainerRef::Resolved(String::from("b"), String::new()),
		],

		Links: vec![
			RelationRow::Struct {
				From: String::from("a"),

				To: String::from("b"),

				Relation: RelationKind::Enum::Contains,

				Label: String::new(),
			},
			RelationRow::Struct {
				From: String::from("b"),

				To: String::from("a"),

				Relation: RelationKind::Enum::Contains,

				Label: String::new(),
			},
		],
	};

	assert!(!Cyclic.Is_Acyclic());

	assert!(Cyclic.Validate().is_err());

	let Missing = ContainerGraph {
		Containers: vec![ContainerRef::Resolved(
			String::from("a"),
			String::new(),
		)],

		Links: vec![RelationRow::Struct {
			From: String::from("a"),

			To: String::from("missing"),

			Relation: RelationKind::Enum::Contains,

			Label: String::new(),
		}],
	};

	assert!(Missing.Validate().is_err());
}

#[test]
fn Placeholder_States_Count_And_Resolve() {
	let Hole: Placeholder = Placeholder::From_Body(
		String::from("placeholder:1"),
		PlaceholderFields::Struct {
			Slot: String::from("Body"),
			Expected: String::from("Entity"),
			State: PlaceholderState::Enum::Missing,
			Required: true,
			..Default::default()
		},
	);

	assert!(Hole.Is_Unresolved());

	assert!(Hole.Is_Missing_Or_Stub());

	assert!(!Hole.Is_Resolved());

	assert_eq!(Hole.Container_Count(), ContainerCount::New(1));

	assert!(Hole.Validate().is_ok());

	let mut Resolved = Hole.clone();

	Resolved.Resolve("entity:1");

	assert!(Resolved.Is_Resolved());

	assert_eq!(Resolved.Body.Resolution, "entity:1");

	assert!(Resolved.Validate().is_ok());

	let Invalid: Placeholder = Placeholder::From_Body(
		String::from("placeholder:2"),
		PlaceholderFields::Struct {
			Slot: String::from("Body"),
			State: PlaceholderState::Enum::Resolved,
			..Default::default()
		},
	);

	assert!(Invalid.Validate().is_err());

	assert!(PlaceholderState::Enum::Stub.Is_Missing_Or_Stub());

	assert!(PlaceholderState::Enum::Deferred.Is_Unresolved());
}

#[test]
fn Measurement_Algebra_Is_Typed_And_Validated() {
	let Measure = ContainerMeasure {
		Unit: ContainerUnit::One(),

		Count: ContainerCount::New(4),

		Weight: ContainerWeight::New(10),

		Coverage: ContainerRatio::Coverage(
			ContainerCount::New(3),
			ContainerCount::New(4),
		),

		Fulfillment: ContainerRatio::Fulfillment(
			ContainerCount::New(4),
			ContainerCount::New(4),
		),

		Support_Score: ContainerScore::New(50.0, ContainerWeight::New(10)),

		Disabled: ContainerCount::New(1),
	};

	assert_eq!(Measure.Unit, ContainerUnit::One());

	assert_eq!(Measure.Count, ContainerCount::New(4));

	assert_eq!(Measure.Weight, ContainerWeight::New(10));

	assert_eq!(
		Measure.Coverage,
		ContainerRatio::New(ContainerCount::New(3), ContainerCount::New(4))
	);

	assert_eq!(Measure.Coverage.Ratio(), 0.75);

	assert_eq!(Measure.Support_Score.Value(), 50.0);

	assert!(Measure.Validate().is_ok());

	let InvalidScore = ContainerMeasure {
		Support_Score: ContainerScore::New(150.0, ContainerWeight::New(1)),
		..Default::default()
	};

	assert!(InvalidScore.Validate().is_err());

	let mut Total = Measure.clone();

	Total.Add(&Measure);

	assert_eq!(Total.Count, ContainerCount::New(8));

	assert_eq!(Total.Disabled, ContainerCount::New(2));

	assert_eq!(
		ContainerRatio::Coverage(
			ContainerCount::New(1),
			ContainerCount::New(2)
		)
		.Percent(),
		50.0
	);

	assert_eq!(ContainerDimension::Enum::Coverage.Unit(), ContainerUnit::One());

	assert_eq!(
		ContainerRange::New(ContainerCount::New(2), ContainerCount::New(5))
			.Len(),
		ContainerCount::New(3)
	);

	assert!(
		ContainerRange::New(ContainerCount::New(5), ContainerCount::New(2))
			.Validate()
			.is_err()
	);

	assert_eq!(
		ContainerDelta::New(
			ContainerCount::New(1),
			ContainerCount::New(2),
			ContainerCount::New(3)
		)
		.Total(),
		ContainerCount::New(6)
	);

	assert_eq!(
		ContainerDelta::New(
			ContainerCount::New(1),
			ContainerCount::New(2),
			ContainerCount::New(3)
		)
		.Net(),
		-1
	);

	assert_eq!(
		ContainerQuantity::<CoverageDimension>::New(
			ContainerCount::New(1),
			ContainerWeight::New(2)
		)
		.Dimension(),
		ContainerDimension::Enum::Coverage
	);

	assert_eq!(ContainerUnit::Symbol, "C");

	assert_eq!(
		ContainerCount::New(2).Saturating_Add(ContainerCount::New(3)),
		ContainerCount::New(5)
	);
}

#[test]
fn Carrier_Sorts_Entity_Atom_And_Universe_Exclude_Self() {
	assert!(UniverseSort::Level > EntitySort::Level);

	assert!(EntitySort::Level > ValueSort::Level);

	let CarrierValue = Carrier::<EntitySort>::New(Entity::Atom(Atom::Null));

	assert_eq!(CarrierValue.Sort_Name(), "Entity");

	assert_eq!(CarrierValue.Sort_Level(), EntitySort::Level);

	let Back: Entity = Entity::from(CarrierValue);

	assert_eq!(Back.Kind_Of(), EntityKind::Enum::Atom);

	assert_eq!(Atom::Number(1.0), Atom::Number(1.0));

	assert_ne!(Atom::Number(1.0), Atom::Number(2.0));

	assert_eq!(
		Atom::List(vec![Atom::Text(String::from("x")), Atom::Bool(true)]),
		Atom::List(vec![Atom::Text(String::from("x")), Atom::Bool(true)])
	);

	let SelfMember = Universe::From_Body(
		String::from("universe:root"),
		UniverseFields::Struct {
			CarrierSorts: vec![
				SortKind::Enum::Entity,
				SortKind::Enum::Universe,
			],
			Members: vec![ContainerRef::Resolved(
				String::from("universe:root"),
				String::new(),
			)],
			..Default::default()
		},
	);

	assert!(SelfMember.Validate_Membership().is_err());

	assert!(!SelfMember.Excludes_Self());

	let ValidUniverse = Universe::From_Body(
		String::from("universe:root"),
		UniverseFields::Struct {
			CarrierSorts: vec![
				SortKind::Enum::Entity,
				SortKind::Enum::Universe,
			],
			Members: vec![ContainerRef::Resolved(
				String::from("entity:1"),
				String::new(),
			)],
			..Default::default()
		},
	);

	assert!(ValidUniverse.Validate_Membership().is_ok());

	assert!(ValidUniverse.Excludes_Self());

	assert!(ValidUniverse.Validate().is_ok());

	assert_eq!(ValidUniverse.Sort_Count(), 2);
}

#[test]
fn Closed_Families_Round_Trip_Canonical_Labels() {
	for Each in NoticeStatus::Enum::ALL {
		assert_eq!(NoticeStatus::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in NoticeFacet::Enum::ALL {
		assert_eq!(NoticeFacet::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in ChannelKind::Enum::ALL {
		assert_eq!(ChannelKind::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in RelationKind::Enum::ALL {
		assert_eq!(RelationKind::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in PlaceholderState::Enum::ALL {
		assert_eq!(
			PlaceholderState::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in ContainerDimension::Enum::ALL {
		assert_eq!(
			ContainerDimension::Enum::From_Str(Each.As_Str()),
			Some(*Each)
		);
	}

	for Each in SortKind::Enum::ALL {
		assert_eq!(SortKind::Enum::From_Str(Each.As_Str()), Some(*Each));
	}

	for Each in EntityKind::Enum::ALL {
		assert_eq!(EntityKind::Enum::From_Str(Each.As_Str()), Some(*Each));
	}
}

#[test]
fn Expanded_Measurement_Rows_Project_From_ContainerMeasure() {
	let Measure = ContainerMeasure {
		Unit: ContainerUnit::One(),

		Count: ContainerCount::New(4),

		Weight: ContainerWeight::New(10),

		Coverage: ContainerRatio::Coverage(
			ContainerCount::New(3),
			ContainerCount::New(4),
		),

		Support_Score: ContainerScore::New(50.0, ContainerWeight::New(10)),

		Disabled: ContainerCount::New(1),
		..Default::default()
	};

	let Row: ContainerMeasurement = ContainerMeasurement::From_Body(
		String::from("measurement:1"),
		MeasurementRowFields::From_Measure(&Measure),
	);

	assert!(Row.Validate().is_ok());

	assert_eq!(Row.Body.Count, ContainerCount::New(4));

	assert_eq!(Row.Body.Ratio, Measure.Coverage);

	assert_eq!(Row.Body.To_Measure().Support_Score, Measure.Support_Score);

	assert!(Row.Measure_Text().starts_with("container ContainerMeasurement:"));

	let Coverage: ContainerCoverage = ContainerCoverage::From_Body(
		String::from("coverage:1"),
		MeasurementRowFields::Struct {
			Dimension: ContainerDimension::Enum::Coverage,
			Ratio: ContainerRatio::Coverage(
				ContainerCount::New(3),
				ContainerCount::New(4),
			),
			..Default::default()
		},
	);

	assert!(Coverage.Validate().is_ok());

	let Invalid: ContainerCoverage = ContainerCoverage::From_Body(
		String::from("coverage:2"),
		MeasurementRowFields::Struct {
			Dimension: ContainerDimension::Enum::Coverage,
			Ratio: ContainerRatio::New(
				ContainerCount::New(1),
				ContainerCount::Zero(),
			),
			..Default::default()
		},
	);

	assert!(Invalid.Validate().is_err());
}

#[test]
fn Expanded_Operation_Boundary_Runtime_Collection_Rows_Validate() {
	let Task: ContainerTask = ContainerTask::From_Body(
		String::from("task:1"),
		OperationRowFields::Struct {
			Name: String::from("Build"),
			Kind: String::from("Task"),
			..Default::default()
		},
	);

	assert!(Task.Validate().is_ok());

	let UnnamedTask: ContainerTask = ContainerTask::From_Body(
		String::from("task:2"),
		OperationRowFields::Struct::default(),
	);

	assert!(UnnamedTask.Validate().is_err());

	let Boundary: ContainerBoundary = ContainerBoundary::From_Body(
		String::from("boundary:1"),
		BoundaryRowFields::Struct {
			Name: String::from("IPC"),
			..Default::default()
		},
	);

	assert!(Boundary.Validate().is_ok());

	let Runtime: ContainerRuntime = ContainerRuntime::From_Body(
		String::from("runtime:1"),
		RuntimeRowFields::Struct {
			Name: String::from("Mountain"),
			..Default::default()
		},
	);

	assert!(Runtime.Validate().is_ok());

	let Collection: ContainerRegistry = ContainerRegistry::From_Body(
		String::from("registry:1"),
		CollectionRowFields::Struct {
			Name: String::from("Types"),
			Count: ContainerCount::New(2),
			Capacity: ContainerCount::New(8),
			..Default::default()
		},
	);

	assert!(Collection.Validate().is_ok());

	let Instrument: ContainerCounter = ContainerCounter::From_Body(
		String::from("counter:1"),
		InstrumentRowFields::Struct {
			Name: String::from("Containers"),
			Dimension: ContainerDimension::Enum::Count,
			..Default::default()
		},
	);

	assert!(Instrument.Validate().is_ok());

	let AtomRow: AtomContainer = AtomContainer::From_Body(
		String::from("atom:1"),
		Atom::Text(String::from("x")),
	);

	assert_eq!(AtomRow.Body, Atom::Text(String::from("x")));

	assert_eq!(NestKind::Name, "Container");

	assert_eq!(UniverseKind::Name, "Universe");

	assert_eq!(ContainerMeasurementKind::Name, "ContainerMeasurement");

	assert_eq!(ContainerTaskKind::Name, "ContainerTask");

	assert_eq!(ContainerRegistryKind::Name, "ContainerRegistry");
}
