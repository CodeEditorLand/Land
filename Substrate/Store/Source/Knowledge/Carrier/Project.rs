//! # LibraryStore::Knowledge::Carrier::Project: project canonical Container/Carrier rows from derived knowledge
//!
//! ## Contract
//! - `Fn(<Store>)` MUST read every derived row and project the canonical
//!   Carrier rows into the seven Knowledge Carrier families in one idempotent
//!   pass: `Container` (one per derived row, identity `Derived/<Kind>/<Key>`),
//!   `ContainerFacet` (re-keyed to the Container identity),
//!   `ContainerChannel`/`ContainerRoute`/`ContainerDelivery` (when a Channel
//!   slot is present), `ContainerPlaceholder` (Missing/Stub/FallbackOnly rows)
//!   and `ContainerMeasurement` (Count, Weight, Score, Coverage and Impact
//!   dimensions from the Measure slot, unit C, closed dimension).
//! - Every family write replaces its table, so stale projected rows disappear;
//!   an invalid measurement score is refused by name, never silently clamped.
//!
//! ## Limits
//! - Projection only; derivation of derived rows stays in Rest/Maintain.

/// Counts of the Carrier rows written by one projection pass.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Outcome {
	/// Container rows written.
	pub Containers: usize,

	/// ContainerFacet rows written.
	pub Facets: usize,

	/// ContainerChannel rows written.
	pub Channels: usize,

	/// ContainerRoute rows written.
	pub Routes: usize,

	/// ContainerDelivery rows written.
	pub Deliveries: usize,

	/// ContainerPlaceholder rows written.
	pub Placeholders: usize,

	/// ContainerMeasurement rows written.
	pub Measurements: usize,
}

/// Read every derived row and project the canonical Carrier rows into the
/// store.
pub fn Fn(Store: &std::path::Path) -> Result<Outcome, String> {
	let Rows = crate::Derived::Read::All::Fn(Store)?;

	From_Derived(Store, &Rows)
}

/// Project canonical Carrier rows from an explicit derived row slice.
pub fn From_Derived(
	Store: &std::path::Path,

	Rows: &[crate::Derived::Row::DerivedRowType],
) -> Result<Outcome, String> {
	let mut Containers: Vec<Container::Type> = Vec::new();

	let mut Facets: Vec<ContainerFacet::Type> = Vec::new();

	let mut Channels: Vec<ContainerChannel::Type> = Vec::new();

	let mut Routes: Vec<ContainerRoute::Type> = Vec::new();

	let mut Deliveries: Vec<ContainerDelivery::Type> = Vec::new();

	let mut Placeholders: Vec<ContainerPlaceholder::Type> = Vec::new();

	let mut Measurements: Vec<ContainerMeasurement::Type> = Vec::new();

	for Row in Rows {
		Row.Validate()?;

		let ID = format!("Derived/{}/{}", Row.Kind.Name(), Row.Key);

		let Container_Row = Row.Container();

		let Body = Row
			.Values
			.iter()
			.map(|Each| format!("{}={}", Each.Name, Slot_Text(Each)))
			.collect::<Vec<_>>()
			.join(";");

		let Facets: Vec<Carrier::FacetRow::Struct> = Container_Row
			.Facets
			.iter()
			.map(|Each| {
				let mut Facet = Each.clone();

				Facet.ID = format!("{}/{}", ID, Facet.Name);

				Facet.Subject = ID.clone();

				Facet
			})
			.collect();

		let Channel = &Container_Row.Channel;

		let Channel_Present = !Channel.ChannelID.is_empty()
			|| !Channel.Route.is_empty()
			|| !Channel.Table.is_empty()
			|| !Channel.Dispatch.is_empty()
			|| !Channel.Subscriber.is_empty()
			|| Channel.ChannelKind != Carrier::ChannelKind::Enum::Channel;

		if Channel_Present {
			let Channel_ID = if Channel.ChannelID.is_empty() {
				format!("{}/Channel", ID)
			} else {
				Channel.ChannelID.clone()
			};

			Channels.push(ContainerChannel::Type {
				ID: Channel_ID.clone(),

				Channel: Channel.clone(),

				Provenance: Row.Provenance.clone(),
			});

			Routes.push(ContainerRoute::Type {
				ID: format!("{}/Route", Channel_ID),

				Route: Channel.Route_Of(),

				Provenance: Row.Provenance.clone(),
			});

			Deliveries.push(ContainerDelivery::Type {
				ID: format!("{}/Delivery", Channel_ID),

				Delivery: Channel.Delivery_Of(),

				Provenance: Row.Provenance.clone(),
			});
		}

		let Status = Row.Status();

		if matches!(
			Status,
			Carrier::NoticeStatus::Enum::Missing
				| Carrier::NoticeStatus::Enum::Stub
				| Carrier::NoticeStatus::Enum::FallbackOnly
		) {
			let State = match Status {
				Carrier::NoticeStatus::Enum::Missing => {
					Carrier::PlaceholderState::Enum::Missing
				},

				Carrier::NoticeStatus::Enum::Stub => {
					Carrier::PlaceholderState::Enum::Stub
				},

				_ => Carrier::PlaceholderState::Enum::FallbackOnly,
			};

			Placeholders.push(ContainerPlaceholder::Type {
				ID: format!("{}/Placeholder", ID),

				Placeholder: Carrier::PlaceholderFields::Struct {
					Slot: String::from("Container"),

					Expected: Row.Kind.Name().to_string(),

					ExpectedContainer: String::new(),

					State,

					Resolution: String::new(),

					Fallback: String::new(),

					Required: true,

					Cardinality: String::from("1"),

					Constraints: String::new(),

					Origin: Container_Row.Origin.clone(),

					Provenance: Row.Provenance.clone(),
				},
			});
		}

		let Measure = &Container_Row.Measure;

		let Weight = Measure.Weight;

		if Measure.Count.0 > 0
			|| Measure.Weight.0 > 0
			|| Measure.Disabled.0 > 0
			|| Measure.Support_Score.Score != 0.0
			|| Measure.Coverage.Numerator.0 > 0
			|| Measure.Coverage.Denominator.0 > 0
		{
			if Measure.Count.0 > 0 {
				Measurements.push(Measurement(
					&ID,
					&Row.Provenance,
					&Row.Source_Digest,
					"Count",
					Carrier::ContainerDimension::Enum::Count,
					Measure.Count,
					Weight,
					Carrier::ContainerRatio::default(),
					Carrier::ContainerScore::default(),
				));
			}

			if Measure.Weight.0 > 0 {
				Measurements.push(Measurement(
					&ID,
					&Row.Provenance,
					&Row.Source_Digest,
					"Weight",
					Carrier::ContainerDimension::Enum::Weight,
					Carrier::ContainerCount::Zero(),
					Weight,
					Carrier::ContainerRatio::default(),
					Carrier::ContainerScore::default(),
				));
			}

			if Measure.Disabled.0 > 0 {
				Measurements.push(Measurement(
					&ID,
					&Row.Provenance,
					&Row.Source_Digest,
					"Impact",
					Carrier::ContainerDimension::Enum::Impact,
					Measure.Disabled,
					Carrier::ContainerWeight::New(Measure.Disabled.0),
					Carrier::ContainerRatio::default(),
					Carrier::ContainerScore::default(),
				));
			}

			if Measure.Coverage.Numerator.0 > 0
				|| Measure.Coverage.Denominator.0 > 0
			{
				Measurements.push(Measurement(
					&ID,
					&Row.Provenance,
					&Row.Source_Digest,
					"Coverage",
					Carrier::ContainerDimension::Enum::Coverage,
					Measure.Coverage.Numerator,
					Carrier::ContainerWeight::New(
						Measure.Coverage.Denominator.0,
					),
					Measure.Coverage,
					Carrier::ContainerScore::default(),
				));
			}

			if Measure.Support_Score.Score != 0.0 {
				Measure.Support_Score.Validate().map_err(|Why| {
					format!(
						"derived row `{}` has an invalid measurement score: {Why}",
						Row.Key
					)
				})?;

				Measurements.push(Measurement(
					&ID,
					&Row.Provenance,
					&Row.Source_Digest,
					"Score",
					Carrier::ContainerDimension::Enum::Score,
					Carrier::ContainerCount::Zero(),
					Weight,
					Carrier::ContainerRatio::default(),
					Measure.Support_Score,
				));
			}
		}

		Containers.push(Container::Type {
			ID,

			Kind: Row.Kind.Name().to_string(),

			Body,

			Status,

			Authority: Container_Row.Authority.clone(),

			Rule: Container_Row.Rule.clone(),

			Origin: Container_Row.Origin.clone(),

			Measure: Container_Row.Measure.clone(),

			Context: Container_Row.Context.clone(),

			Channel: Container_Row.Channel.clone(),

			Link: Container_Row.Link.clone(),

			Ability: Container_Row.Ability.clone(),

			View: Container_Row.View.clone(),

			Store: Container_Row.Store.clone(),

			Layout: Container_Row.Layout.clone(),

			Wire: Container_Row.Wire.clone(),

			Shape: Container_Row.Shape.clone(),

			Facets,

			Provenance: Row.Provenance.clone(),

			SourceDigest: Row.Source_Digest.clone(),
		});
	}

	Container::Write(Store, &Containers)?;

	ContainerFacet::Write(Store, &Facets)?;

	ContainerChannel::Write(Store, &Channels)?;

	ContainerRoute::Write(Store, &Routes)?;

	ContainerDelivery::Write(Store, &Deliveries)?;

	ContainerPlaceholder::Write(Store, &Placeholders)?;

	ContainerMeasurement::Write(Store, &Measurements)?;

	Ok(Outcome {
		Containers: Containers.len(),

		Facets: Facets.len(),

		Channels: Channels.len(),

		Routes: Routes.len(),

		Deliveries: Deliveries.len(),

		Placeholders: Placeholders.len(),

		Measurements: Measurements.len(),
	})
}

#[allow(clippy::too_many_arguments)]
fn Measurement(
	ID: &str,

	Provenance: &str,

	Source_Digest: &str,

	Suffix: &str,

	Dimension: Carrier::ContainerDimension::Enum,

	Count: Carrier::ContainerCount,

	Weight: Carrier::ContainerWeight,

	Ratio: Carrier::ContainerRatio,

	Score: Carrier::ContainerScore,
) -> ContainerMeasurement::Type {
	ContainerMeasurement::Type {
		ID: format!("{}/Measurement/{Suffix}", ID),

		Subject: ID.to_string(),

		Dimension,

		Unit: Carrier::ContainerUnit,

		Count,

		Weight,

		Ratio,

		Score,

		Provenance: Provenance.to_string(),

		SourceDigest: Source_Digest.to_string(),
	}
}

fn Slot_Text(Column: &crate::Derived::Column::DerivedColumn) -> String {
	match &Column.Value {
		crate::Derived::Value::DerivedValueEnum::Text(Text) => Text.clone(),

		crate::Derived::Value::DerivedValueEnum::Flag(Flag) => Flag.to_string(),

		crate::Derived::Value::DerivedValueEnum::Unsigned(Number) => {
			Number.to_string()
		},

		crate::Derived::Value::DerivedValueEnum::TextList(Items) => {
			Items.join(",")
		},
	}
}

use super::{
	Container,
	ContainerChannel,
	ContainerDelivery,
	ContainerFacet,
	ContainerMeasurement,
	ContainerPlaceholder,
	ContainerRoute,
};
