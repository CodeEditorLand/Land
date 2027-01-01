//! # LibraryStore::Test::Derived::container_projection_round_trips: derived rows project to canonical Container rows and back
//!
//! ## Contract
//!
//! - `Row::DerivedRowType::Container` MUST project identity, Body slots,
//!   Origin, closed Status, Measure counts/weight/score and NoticeFacet-named
//!   facet rows; `From_Container` MUST canonicalize the legacy row into
//!   canonical slot columns whose `Container` projection preserves the slot
//!   values.
//! - `Declaration::Validate_Container` MUST accept the projected Container row
//!   and refuse an undeclared Body slot.

#[test]
fn Fn() {
	let Row = Row::DerivedRowType {
		Kind: Kind::DerivedKindEnum::Container,

		Key: String::from("SurfaceDescriptor:x.y"),

		Values: vec![
			Text("Status", "Verified"),
			Unsigned("Weight", 3),
			Unsigned("Total", 5),
			Text("SupportScore", "87.50"),
			Text("Knowledge", "facet-value"),
		],

		Provenance: String::from("Maintain.Codegen.Transport"),

		Source_Digest: String::from(
			"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef",
		),
	};

	let Container = Row.Container();

	assert_eq!(Container.NoticeID, "SurfaceDescriptor:x.y");

	assert_eq!(Container.Body.Slots, Row.Values);

	assert_eq!(Container.Status, Carrier::NoticeStatus::Enum::Verified);

	assert_eq!(Container.Origin.Generator, "Maintain.Codegen.Transport");

	assert_eq!(Container.Origin.Upstream_Digest, Row.Source_Digest);

	assert_eq!(Container.Measure.Weight.Value(), 3);

	assert_eq!(Container.Measure.Count.Value(), 5);

	assert!(
		(Container.Measure.Support_Score.Value() - 87.5).abs() < f64::EPSILON
	);

	assert_eq!(Container.Facets.len(), 1);

	assert_eq!(
		Container.Facets[0].Facet,
		Carrier::NoticeFacet::Enum::Knowledge
	);

	assert_eq!(Container.Facets[0].Subject, "SurfaceDescriptor:x.y");

	assert!(Container.Validate().is_ok());

	let Back = Row::DerivedRowType::From_Container(
		Kind::DerivedKindEnum::Container,
		&Container,
	);

	assert!(Back.Validate().is_ok(), "canonicalized row validates");

	assert!(Back.Values.iter().any(|Each| Each.Name == "NoticeID"));

	assert_eq!(Back.Column_Text("Status"), "Verified");

	assert_eq!(Back.Column_Unsigned("Measure.Count"), 5);

	assert_eq!(Back.Container().Status, Carrier::NoticeStatus::Enum::Verified);

	assert_eq!(Back.Container().Measure.Count.Value(), 5);

	assert!(
		Schema::For::Fn(Kind::DerivedKindEnum::Container)
			.Validate_Container(Kind::DerivedKindEnum::Container, &Container)
			.is_ok()
	);

	let mut Bad = Row.clone();

	Bad.Values.push(Text("Undeclared", "x"));

	assert!(
		Schema::For::Fn(Kind::DerivedKindEnum::Container)
			.Validate_Container(
				Kind::DerivedKindEnum::Container,
				&Bad.Container()
			)
			.is_err(),
		"an undeclared Body slot is refused"
	);

	let mut Plain = Row.clone();

	Plain.Values.retain(|Each| Each.Name != "Status");

	assert_eq!(Plain.Container().Status, Carrier::NoticeStatus::Enum::Declared);
}

fn Text(Name: &str, Value: &str) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Text(Value.to_string()),
	}
}

fn Unsigned(Name: &str, Value: u64) -> Column::DerivedColumn {
	Column::DerivedColumn {
		Name: Name.to_string(),

		Value: Value::DerivedValueEnum::Unsigned(Value),
	}
}

use LibraryStore::Derived::{Column, Kind, Row, Schema, Value};
