//! # LibraryStore::Test::Container::rows_round_trip_and_refuse_invalid: Container/Carrier rows round-trip and refuse invalid rows

#[test]
fn Fn() {
	let At = Scratch("carrier-container");

	let Row = Container::Type {
		ID: String::from("container:test"),

		Kind: String::from("SurfaceDescriptor"),

		Body: String::from("body"),

		Status: Carrier::NoticeStatus::Enum::Verified,

		Authority: String::from("Owner"),

		Rule: Carrier::RuleFields::default(),

		Origin: Carrier::OriginFields::default(),

		Measure: Carrier::ContainerMeasure::default(),

		Context: Carrier::ContextFields::default(),

		Channel: Carrier::Channel::default(),

		Link: Carrier::LinkFields::default(),

		Ability: Carrier::AbilityFields::default(),

		View: Carrier::ViewFields::default(),

		Store: Carrier::StoreFields::default(),

		Layout: Carrier::LayoutFields::default(),

		Wire: Carrier::WireFields::default(),

		Shape: Carrier::ShapeFields::default(),

		Facets: vec![Carrier::FacetRow::Struct {
			ID: String::from("container:test/Identity"),

			Facet: Carrier::NoticeFacet::Enum::Identity,

			Subject: String::from("container:test"),

			Name: String::from("Identity"),

			Value: String::from("x"),

			Source: String::from("test"),

			Provenance: String::from("Maintain.Test"),

			Weight: 1,
		}],

		Provenance: String::from("Maintain.Test"),

		SourceDigest: String::new(),
	};

	Container::Write(&At, &[Row.clone()]).expect("write");

	let Rows = Container::Read(&At).expect("read");

	assert_eq!(Rows, vec![Row.clone()]);

	let mut Bad = Row.clone();

	Bad.ID = String::from("container:other");

	Bad.Facets[0].Subject = String::from("container:test");

	assert!(
		Container::Write(&At, &[Bad]).is_err(),
		"a facet naming another subject is refused"
	);

	let mut Channel = Carrier::Channel::default();

	Channel.ChannelID = String::from("channel:other");

	assert!(
		ContainerChannel::Write(
			&At,
			&[ContainerChannel::Type {
				ID: String::from("channel:test"),

				Channel,

				Provenance: String::from("test"),
			}],
		)
		.is_err(),
		"a channel whose ChannelID differs from the row id is refused"
	);

	let Placeholder = Carrier::PlaceholderFields::Struct {
		Slot: String::from("slot"),

		State: Carrier::PlaceholderState::Enum::Resolved,

		Resolution: String::new(),

		Provenance: String::from("test"),

		..Carrier::PlaceholderFields::Struct::default()
	};

	assert!(
		ContainerPlaceholder::Write(
			&At,
			&[ContainerPlaceholder::Type {
				ID: String::from("placeholder:test"),

				Placeholder,
			}],
		)
		.is_err(),
		"a resolved placeholder without a resolution identity is refused"
	);

	let Measurement = ContainerMeasurement::Type {
		ID: String::from("measurement:test"),

		Subject: String::from("container:test"),

		Dimension: Carrier::ContainerDimension::Enum::Coverage,

		Unit: Carrier::ContainerUnit,

		Count: Carrier::ContainerCount::One(),

		Weight: Carrier::ContainerWeight::Zero(),

		Ratio: Carrier::ContainerRatio::Coverage(
			Carrier::ContainerCount::One(),
			Carrier::ContainerCount::Zero(),
		),

		Score: Carrier::ContainerScore::New(
			100.0,
			Carrier::ContainerWeight::Zero(),
		),

		Provenance: String::from("test"),

		SourceDigest: String::new(),
	};

	assert!(
		ContainerMeasurement::Write(&At, &[Measurement.clone()]).is_err(),
		"a positive numerator without a denominator is refused"
	);

	let mut Good = Measurement.clone();

	Good.Ratio = Carrier::ContainerRatio::Coverage(
		Carrier::ContainerCount::One(),
		Carrier::ContainerCount::One(),
	);

	ContainerMeasurement::Write(&At, &[Good.clone()])
		.expect("valid measurement");

	let mut Bad_Score = Good.clone();

	Bad_Score.ID = String::from("measurement:score");

	Bad_Score.Score =
		Carrier::ContainerScore::New(200.0, Carrier::ContainerWeight::Zero());

	assert!(
		ContainerMeasurement::Write(&At, &[Bad_Score]).is_err(),
		"a score outside 0..=100 is refused"
	);

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Knowledge::{
	Container,
	ContainerChannel,
	ContainerMeasurement,
	ContainerPlaceholder,
};

use crate::Support::Shared::Scratch::Fn as Scratch;
