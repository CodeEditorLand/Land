//! # LibraryStore::Test::Derived::canonical_slot_columns: canonical Container slot columns round-trip, validate and migrate
//!
//! ## Contract
//!
//! - `Row::DerivedRowType::From_Container` MUST serialize every canonical slot
//!   and the Body payload into canonical slot columns; `Container` MUST rebuild
//!   the same canonical Container row from those columns.
//! - `Codec::Encode`/`Decode`/`Decode_View` MUST round-trip canonical slot
//!   columns and refuse invalid slot shapes.
//! - `Slot::Validate` MUST refuse unknown slot fields, wrong shapes, invalid
//!   closed enum values, a NoticeID disagreement and invalid measure ratios.
//! - `Schema::All::Slot_Set` MUST declare a canonical slot set for every kind,
//!   `Slot_Descriptors` MUST filter to that set and every kind MUST register
//!   its `1 -> 2` canonical-slot migration step.

#[test]
fn Fn() {
	let Container = Canonical_Container();

	let Row = Row::DerivedRowType::From_Container(
		Kind::DerivedKindEnum::Container,
		&Container,
	);

	assert!(Row.Validate().is_ok(), "canonical row validates");

	assert_eq!(Row.NoticeID(), "Row/1");

	assert_eq!(Row.Column_Text("NoticeID"), "Row/1");

	assert_eq!(Row.Column_Text("Status"), "Verified");

	assert_eq!(Row.Column_Unsigned("Measure.Count"), 5);

	assert!(Row.Values.iter().any(|Each| Each.Name == "Rule.Policy"));

	assert!(Row.Values.iter().any(|Each| Each.Name == "Facets.Knowledge"));

	// Codec LDK1 round-trips canonical Container slots.
	let Encoded = Codec::Encode(&Row).expect("encodes canonical row");

	assert_eq!(&Encoded[..4], b"LDK1");

	assert_eq!(Codec::Decode(&Encoded).expect("decodes canonical row"), Row);

	Codec::Decode_View(&Encoded).expect("decodes canonical view");

	// From_Container -> Codec -> Decode -> Container preserves every slot.
	let Back = Row.Container();

	assert_eq!(Back, Container);

	// The declaration validates the canonical Container row.
	Schema::Validate::Fn(&Row)
		.expect("canonical row validates against declaration");

	Schema::For::Fn(Kind::DerivedKindEnum::Container)
		.Validate_Container(Kind::DerivedKindEnum::Container, &Container)
		.expect("canonical container validates");

	// Invalid slot shapes and values are refused.
	for (Name, Value) in [
		("Status", Value::DerivedValueEnum::Text(String::from("Nonsense"))),
		("Measure.Count", Value::DerivedValueEnum::Text(String::from("5"))),
		(
			"Channel.ChannelKind",
			Value::DerivedValueEnum::Text(String::from("Bogus")),
		),
		("Facets.NotAFacet", Value::DerivedValueEnum::Text(String::from("x"))),
		("Rule.Bogus", Value::DerivedValueEnum::Text(String::from("x"))),
		(
			"Measure.SupportScore",
			Value::DerivedValueEnum::Text(String::from("150")),
		),
		("Body.", Value::DerivedValueEnum::Text(String::from("x"))),
	] {
		let mut Bad = Row.clone();

		Bad.Values
			.push(Column::DerivedColumn { Name: String::from(Name), Value });

		assert!(Bad.Validate().is_err(), "slot column {Name} is refused");
	}

	let mut Wrong_NoticeID = Row.clone();

	Wrong_NoticeID.Values.push(Column::DerivedColumn {
		Name: String::from("NoticeID"),

		Value: Value::DerivedValueEnum::Text(String::from("Other")),
	});

	assert!(
		Wrong_NoticeID.Validate().is_err(),
		"duplicate NoticeID is refused"
	);

	// Duplicate canonical columns are already refused; a fresh row with a zero
	// denominator and a positive numerator is refused by the slot law.
	let mut Ratio_Row = Row.clone();

	Ratio_Row.Values.retain(|Each| !Each.Name.starts_with("Measure.Coverage_"));

	Ratio_Row.Values.push(Column::DerivedColumn {
		Name: String::from("Measure.Coverage_Numerator"),

		Value: Value::DerivedValueEnum::Unsigned(2),
	});

	Ratio_Row.Values.push(Column::DerivedColumn {
		Name: String::from("Measure.Coverage_Denominator"),

		Value: Value::DerivedValueEnum::Unsigned(0),
	});

	assert!(
		Ratio_Row.Validate().is_err(),
		"positive numerator with zero denominator is refused"
	);

	// Every kind declares a canonical slot set, filtered descriptors and a 1 ->
	// 2 migration step.
	for Each_Kind in Kind::All() {
		let Slots = Schema::All::Slot_Set(Each_Kind);

		for Required in [
			Carrier::Slot::Enum::Identity,
			Carrier::Slot::Enum::Body,
			Carrier::Slot::Enum::Status,
			Carrier::Slot::Enum::Origin,
		] {
			assert!(
				Slots.contains(&Required),
				"{} declares {Required:?}",
				Each_Kind.Name()
			);
		}

		let Descriptors = Schema::For::Fn(Each_Kind).Slot_Descriptors();

		assert!(
			!Descriptors.is_empty(),
			"{} declares slot descriptors",
			Each_Kind.Name()
		);

		for Each in &Descriptors {
			assert!(
				Slots.contains(&Each.Slot),
				"{} descriptor {:?} is in its slot set",
				Each_Kind.Name(),
				Each.Slot
			);
		}

		let Steps = Migration::Steps::Fn(Each_Kind, 1, 2)
			.expect("canonical slot migration step");

		assert_eq!(
			Steps.len(),
			1,
			"{} registers its 1 -> 2 step",
			Each_Kind.Name()
		);

		assert_eq!(Steps[0].Change, "CanonicalSlots");
	}

	// A legacy row migrates to canonical slot columns while preserving its
	// legacy columns.
	let mut Legacy = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::DecisionPolicy,

		Key: String::from("Decision/1"),

		Values: vec![
			Column::DerivedColumn {
				Name: String::from("Status"),

				Value: Value::DerivedValueEnum::Text(String::from("Verified")),
			},
			Column::DerivedColumn {
				Name: String::from("Total"),

				Value: Value::DerivedValueEnum::Unsigned(4),
			},
			Column::DerivedColumn {
				Name: String::from("Weight"),

				Value: Value::DerivedValueEnum::Unsigned(2),
			},
			Column::DerivedColumn {
				Name: String::from("SupportScore"),

				Value: Value::DerivedValueEnum::Text(String::from("50")),
			},
			Column::DerivedColumn {
				Name: String::from("Reason"),

				Value: Value::DerivedValueEnum::Text(String::from("route")),
			},
		],

		Provenance: String::from("Maintain.DecisionPolicy"),

		Source_Digest: String::new(),
	};

	let Steps =
		Migration::Steps::Fn(Kind::DerivedKindEnum::DecisionPolicy, 1, 2)
			.expect("step");

	Migration::Transform::Fn(&mut Legacy, &Steps).expect("migrates");

	assert!(Legacy.Validate().is_ok(), "migrated row validates");

	assert!(Legacy.Values.iter().any(|Each| Each.Name == "NoticeID"));

	assert_eq!(Legacy.Column_Unsigned("Measure.Count"), 4);

	assert_eq!(
		Legacy.Column_Unsigned("Total"),
		4,
		"legacy Body column is preserved"
	);

	let Projected = Legacy.Container();

	assert_eq!(Projected.Status, Carrier::NoticeStatus::Enum::Verified);

	assert_eq!(Projected.Measure.Count.Value(), 4);

	assert_eq!(Projected.Measure.Weight.Value(), 2);

	assert!(
		(Projected.Measure.Support_Score.Value() - 50.0).abs() < f64::EPSILON
	);

	assert_eq!(
		Projected
			.Body
			.Slots
			.iter()
			.find(|Each| Each.Name == "Reason")
			.map(|Each| Each.Value.clone()),
		Some(Value::DerivedValueEnum::Text(String::from("route")))
	);

	// The legacy row still projects through the legacy column mapping before
	// migration.
	let mut Legacy_Only = Legacy.clone();

	Legacy_Only.Values.retain(|Each| {
		!Slot::Is_Canonical(&Each.Name) && !Each.Name.starts_with("Body.")
	});

	let Legacy_Projected = Legacy_Only.Container();

	assert_eq!(Legacy_Projected.Status, Carrier::NoticeStatus::Enum::Declared);

	assert_eq!(Legacy_Projected.Measure.Count.Value(), 4);
}

fn Canonical_Container() -> Row::DerivedContainer {
	Row::DerivedContainer::From_Parts(
		String::from("Row/1"),
		Row::Body::RowBodyRow {
			Slots: vec![Text("Capability", "cap"), Text("Owner", "owner")],
		},
		Carrier::NoticeStatus::Enum::Verified,
		String::from("authority"),
		Carrier::RuleFields {
			Policy: String::from("policy"),

			Guard: String::from("guard"),

			Effect: String::from("effect"),

			Reply: String::from("reply"),

			Tier: String::from("tier"),

			Capability: String::from("cap"),
		},
		Carrier::OriginFields {
			Generator: String::from("Maintain.Test"),

			Upstream_Version: String::from("v1"),

			Upstream_Digest: "a".repeat(64),

			Certificate: String::from("cert"),

			Source: String::from("src"),
		},
		Carrier::ContainerMeasure {
			Unit: Carrier::ContainerUnit::One(),

			Count: Carrier::ContainerCount::New(5),

			Weight: Carrier::ContainerWeight::New(3),

			Coverage: Carrier::ContainerRatio::Coverage(
				Carrier::ContainerCount::New(4),
				Carrier::ContainerCount::New(5),
			),

			Fulfillment: Carrier::ContainerRatio::Fulfillment(
				Carrier::ContainerCount::New(2),
				Carrier::ContainerCount::New(5),
			),

			Support_Score: Carrier::ContainerScore::New(
				87.5,
				Carrier::ContainerWeight::New(3),
			),

			Disabled: Carrier::ContainerCount::New(1),
		},
		Carrier::ContextFields {
			Session: String::from("session"),

			Window: String::from("window"),

			Profile: String::from("profile"),

			Variant: String::from("variant"),

			Scope: String::from("scope"),
		},
		Carrier::LinkFields {
			Source: String::from("source"),

			Target: String::from("target"),

			Relation: String::from("Contains"),

			Label: String::from("label"),

			Part_Of: String::from("part"),

			Contains: String::from("child"),

			Role: String::from("role"),

			Cardinality: String::from("1"),

			Order: 2,

			Weight: 4,
		},
		Carrier::AbilityFields {
			Capability: String::from("cap"),

			Tier: String::from("tier"),

			Gate: String::from("gate"),

			Authority: String::from("authority"),
		},
		Carrier::ViewFields {
			Kind: String::from("view"),

			Selector: String::from("selector"),

			Projection: String::from("projection"),

			Owner: String::from("owner"),
		},
		Carrier::StoreFields {
			Owner: String::from("owner"),

			Kind: String::from("store"),

			Key: String::from("key"),

			Shard: String::from("shard"),

			Version: String::from("version"),
		},
		Carrier::LayoutFields {
			Kind: String::from("layout"),

			Backing: String::from("backing"),

			Cursor: String::from("cursor"),

			Shard: String::from("shard"),
		},
		Carrier::WireFields {
			Codec: String::from("codec"),

			Transport: String::from("transport"),

			Direction: String::from("direction"),

			Framing: String::from("framing"),
		},
		Carrier::ShapeFields {
			Name: String::from("shape"),

			Kind: String::from("kind"),

			Signature: String::from("signature"),

			Pattern: String::from("pattern"),
		},
		Carrier::Channel {
			ChannelKind: Carrier::ChannelKind::Enum::WindIpc,

			ChannelID: String::from("chan/1"),

			Route: String::from("route"),

			Table: String::from("table"),

			Dispatch: String::from("dispatch"),

			Policy: String::from("policy"),

			Filter: String::from("filter"),

			Subscriber: String::from("subscriber"),

			Direction: String::from("direction"),

			Scope: String::from("scope"),

			Correlation: String::from("correlation"),

			Sequence: 7,

			Retention: String::from("retention"),

			Backpressure: String::from("backpressure"),

			Ack: String::from("ack"),

			Reply: String::from("reply"),

			Wire: String::from("wire"),

			Codec: String::from("codec"),

			Event: String::from("event"),

			Message: String::from("message"),

			Priority: String::from("priority"),

			Ordering: String::from("ordering"),

			Compression: String::from("compression"),

			Transport_Hint: String::from("transport-hint"),
		},
		vec![Carrier::FacetRow::Struct {
			ID: String::from("Row/1/Knowledge"),

			Facet: Carrier::NoticeFacet::Enum::Knowledge,

			Subject: String::from("Row/1"),

			Name: String::from("Knowledge"),

			Value: String::from("facet"),

			Source: String::from("Container"),

			Provenance: String::from("Maintain.Test"),

			Weight: 1,
		}],
	)
}

fn Text(Name: &str, Value: &str) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

use Carrier::{FacetRow, NoticeFacet, NoticeStatus};
use LibraryStore::Derived::{
	Codec,
	Column,
	Kind,
	Migration,
	Row,
	Schema,
	Slot,
	Value,
};
