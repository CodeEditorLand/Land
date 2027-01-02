//! # LibraryStore::Test::Container::project_derived_rows_into_carrier_rows: derived rows project into Carrier knowledge rows
//!
//! ## Contract
//! - `Project::From_Derived` MUST write one Container per derived row, re-key
//!   its facets to the Container identity, project a present Channel into
//!   Channel/Route/Delivery rows, map Missing/Stub/FallbackOnly rows to
//!   Placeholder rows and project Measure counts/weight/impact/coverage/score
//!   to typed ContainerMeasurement rows with unit C and closed dimension.
//! - Re-running the projection MUST be idempotent; `Project::Fn` MUST replace
//!   the families from the store's derived rows (clearing stale projected
//!   rows).

#[test]
fn Fn() {
	let At = Scratch("carrier-project");

	let Rows = vec![
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::Container,

			Key: String::from("SurfaceDescriptor:a.b"),

			Values: vec![
				Text("State", "Verified"),
				Unsigned("Weight", 2),
				Unsigned("Total", 4),
				Unsigned("Disabled", 1),
				Text("SupportScore", "75.0"),
				Text("Coverage", "3/4"),
				Text("Knowledge", "facet-value"),
				Text("ChannelKind", "RequestResponse"),
				Text("ChannelID", "chan-1"),
				Text("Route", "route-1"),
				Text("Subscriber", "sub-1"),
			],

			Provenance: String::from("Maintain.Test"),

			Source_Digest: String::new(),
		},
		Row::DerivedRowType {
			Kind: Kind::DerivedKindEnum::GenerationRegistry,

			Key: String::from("GenerationRegistry:x"),

			Values: vec![Text("Status", "Stub")],

			Provenance: String::from("Maintain.Test"),

			Source_Digest: String::new(),
		},
	];

	let Outcome = Project::From_Derived(&At, &Rows).expect("project");

	assert_eq!(Outcome.Containers, 2);

	assert_eq!(Outcome.Facets, 1);

	assert_eq!(Outcome.Channels, 1);

	assert_eq!(Outcome.Routes, 1);

	assert_eq!(Outcome.Deliveries, 1);

	assert_eq!(Outcome.Placeholders, 1);

	assert_eq!(Outcome.Measurements, 5);

	let Surface = Container::For_Kind(&At, "Container").expect("kind");

	assert_eq!(Surface.len(), 1);

	assert_eq!(Surface[0].ID, "Derived/Container/SurfaceDescriptor:a.b");

	assert_eq!(Surface[0].Status, Carrier::NoticeStatus::Enum::Verified);

	assert_eq!(Surface[0].Facets.len(), 1);

	assert_eq!(Surface[0].Facets[0].Subject, Surface[0].ID);

	let Channels = ContainerChannel::Read(&At).expect("channels");

	assert_eq!(Channels.len(), 1);

	assert_eq!(Channels[0].ID, "chan-1");

	assert_eq!(
		Channels[0].Channel.ChannelKind,
		Carrier::ChannelKind::Enum::RequestResponse
	);

	assert_eq!(ContainerRoute::Read(&At).expect("routes").len(), 1);

	assert_eq!(ContainerDelivery::Read(&At).expect("deliveries").len(), 1);

	assert_eq!(
		ContainerPlaceholder::Unresolved(&At).expect("unresolved").len(),
		1
	);

	assert_eq!(
		ContainerPlaceholder::Missing_Or_Stub(&At).expect("missing").len(),
		1
	);

	let Measurements = ContainerMeasurement::For_Subject(
		&At,
		"Derived/Container/SurfaceDescriptor:a.b",
	)
	.expect("measurements");

	assert_eq!(Measurements.len(), 5);

	assert!(
		Measurements.iter().all(|Each| Each.Unit == Carrier::ContainerUnit)
	);

	assert!(Measurements.iter().any(|Each| {
		Each.Dimension == Carrier::ContainerDimension::Enum::Coverage
	}));

	assert!(Measurements.iter().any(|Each| {
		Each.Dimension == Carrier::ContainerDimension::Enum::Score
	}));

	let Again = Project::From_Derived(&At, &Rows).expect("project again");

	assert_eq!(Again, Outcome, "projection is idempotent");

	let Cleared = Project::Fn(&At).expect("project empty store");

	assert_eq!(Cleared.Containers, 0);

	assert_eq!(
		Container::Read(&At).expect("cleared containers").len(),
		0,
		"empty projection replaces stale rows"
	);

	let _ = std::fs::remove_file(&At);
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

use LibraryStore::{
	Derived::{Column, Kind, Row, Value},
	Knowledge::Carrier::{
		Container,
		ContainerChannel,
		ContainerDelivery,
		ContainerMeasurement,
		ContainerPlaceholder,
		ContainerRoute,
		Project,
	},
};

use crate::Support::Shared::Scratch::Fn as Scratch;
