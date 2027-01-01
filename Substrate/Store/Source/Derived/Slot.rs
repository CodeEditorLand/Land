//! # LibraryStore::Derived::Slot: canonical Container slot columns of derived rows
//!
//! ## Contract
//!
//! - Canonical slot column names: `NoticeID`, `ChannelID`, `Status`,
//!   `Authority`, `<Slot>.<Field>` for
//!   Rule/Origin/Measure/Context/Channel/Link/Ability/View/
//!   Store/Layout/Wire/Shape, `Facets.<Facet>` for NoticeFacet facet rows and
//!   `Body.<Name>` for a Body payload column whose name collides with a
//!   canonical slot column. Every other column is a Body payload slot.
//! - `Encode(Container)` MUST serialize every non-default canonical slot and
//!   the Body payload slots into canonical slot columns; `Decode(Row)` MUST
//!   rebuild the Container from canonical slot columns, falling back to the
//!   legacy slot-named domain columns only when the row carries no canonical
//!   slot column (migration input).
//! - `Validate(Row)` MUST refuse an unknown slot prefix, a wrong slot value
//!   shape, an invalid closed enum value (`Status`, `Channel.ChannelKind`,
//!   `Facets.<Facet>`), a malformed measure score and a `NoticeID` column
//!   disagreeing with the row key.
//!
//! ## Limits
//!
//! - Column transport only; schema declarations live in `Derived::Schema::All`,
//!   row projection in `Derived::Row` and binary encoding in `Derived::Codec`.

/// Canonical identity slot column name (`NoticeID`).
pub const NoticeID_Name: &str = "NoticeID";

/// Canonical channel identity slot column name (`ChannelID`).
pub const ChannelID_Name: &str = "ChannelID";

/// Canonical lifecycle status slot column name (`Status`).
pub const Status_Name: &str = "Status";

/// Canonical authority slot column name (`Authority`).
pub const Authority_Name: &str = "Authority";

/// Prefix of a Body payload column whose name collides with a canonical slot
/// column.
pub const Body_Prefix: &str = "Body.";

/// Prefix of a canonical facet column (`Facets.<Facet>`).
pub const Facets_Prefix: &str = "Facets.";

/// Canonical prefixed slot column prefixes in stable order.
pub const SLOT_PREFIXES: &[&str] = &[
	"Rule.", "Origin.", "Measure.", "Context.", "Channel.", "Link.",
	"Ability.", "View.", "Store.", "Layout.", "Wire.", "Shape.",
];

/// Whether `Name` is a canonical slot column name (or a canonical facet
/// column).
pub fn Is_Canonical(Name: &str) -> bool {
	Name == NoticeID_Name
		|| Name == ChannelID_Name
		|| Name == Status_Name
		|| Name == Authority_Name
		|| Name.starts_with(Facets_Prefix)
		|| SLOT_PREFIXES.iter().any(|Prefix| Name.starts_with(Prefix))
}

/// The canonical Container slot that owns a column name, when one does.
pub fn Slot_Of(Name: &str) -> Option<Carrier::Slot::Enum> {
	if Name == NoticeID_Name {
		return Some(Carrier::Slot::Enum::Identity);
	}

	if Name == Status_Name {
		return Some(Carrier::Slot::Enum::Status);
	}

	if Name == Authority_Name {
		return Some(Carrier::Slot::Enum::Authority);
	}

	if Name == ChannelID_Name || Name.starts_with("Channel.") {
		return Some(Carrier::Slot::Enum::Channel);
	}

	if Name.starts_with(Facets_Prefix) {
		return Some(Carrier::Slot::Enum::Facets);
	}

	if Name.starts_with(Body_Prefix) {
		return Some(Carrier::Slot::Enum::Body);
	}

	for (Prefix, Slot) in [
		("Rule.", Carrier::Slot::Enum::Rule),
		("Origin.", Carrier::Slot::Enum::Origin),
		("Measure.", Carrier::Slot::Enum::Measure),
		("Context.", Carrier::Slot::Enum::Context),
		("Link.", Carrier::Slot::Enum::Link),
		("Ability.", Carrier::Slot::Enum::Ability),
		("View.", Carrier::Slot::Enum::View),
		("Store.", Carrier::Slot::Enum::Store),
		("Layout.", Carrier::Slot::Enum::Layout),
		("Wire.", Carrier::Slot::Enum::Wire),
		("Shape.", Carrier::Slot::Enum::Shape),
	] {
		if Name.starts_with(Prefix) {
			return Some(Slot);
		}
	}

	None
}

/// The declared value shape of one canonical slot field column.
pub fn Field_Shape(Name: &str) -> Option<Schema::Shape::SchemaShapeEnum> {
	let (Prefix, Field) = Name.split_once('.')?;

	let Text = Some(Schema::Shape::SchemaShapeEnum::Text);

	let Unsigned = Some(Schema::Shape::SchemaShapeEnum::Unsigned);

	match Prefix {
		"Rule" => {
			match Field {
				"Policy" | "Guard" | "Effect" | "Reply" | "Tier"
				| "Capability" => Text,

				_ => None,
			}
		},

		"Origin" => {
			match Field {
				"Generator" | "Upstream_Version" | "Upstream_Digest"
				| "Certificate" | "Source" => Text,

				_ => None,
			}
		},

		"Measure" => {
			match Field {
				"Count"
				| "Weight"
				| "Disabled"
				| "Coverage_Numerator"
				| "Coverage_Denominator"
				| "Fulfillment_Numerator"
				| "Fulfillment_Denominator" => Unsigned,

				"SupportScore" => Text,

				_ => None,
			}
		},

		"Context" => {
			match Field {
				"Session" | "Window" | "Profile" | "Variant" | "Scope" => Text,

				_ => None,
			}
		},

		"Channel" => {
			match Field {
				"Sequence" => Unsigned,

				"ChannelKind" | "Route" | "Table" | "Dispatch" | "Policy"
				| "Filter" | "Subscriber" | "Direction" | "Scope"
				| "Correlation" | "Retention" | "Backpressure" | "Ack"
				| "Reply" | "Wire" | "Codec" | "Event" | "Message"
				| "Priority" | "Ordering" | "Compression" | "TransportHint" => Text,

				_ => None,
			}
		},

		"Link" => {
			match Field {
				"Order" | "Weight" => Unsigned,

				"Source" | "Target" | "Relation" | "Label" | "PartOf"
				| "Contains" | "Role" | "Cardinality" => Text,

				_ => None,
			}
		},

		"Ability" => {
			match Field {
				"Capability" | "Tier" | "Gate" | "Authority" => Text,

				_ => None,
			}
		},

		"View" => {
			match Field {
				"Kind" | "Selector" | "Projection" | "Owner" => Text,

				_ => None,
			}
		},

		"Store" => {
			match Field {
				"Owner" | "Kind" | "Key" | "Shard" | "Version" => Text,

				_ => None,
			}
		},

		"Layout" => {
			match Field {
				"Kind" | "Backing" | "Cursor" | "Shard" => Text,

				_ => None,
			}
		},

		"Wire" => {
			match Field {
				"Codec" | "Transport" | "Direction" | "Framing" => Text,

				_ => None,
			}
		},

		"Shape" => {
			match Field {
				"Name" | "Kind" | "Signature" | "Pattern" => Text,

				_ => None,
			}
		},

		_ => None,
	}
}

/// Whether `Name` is declared by the canonical slot contract (for
/// Schema::Declaration).
pub fn Is_Declared(Name: &str) -> bool {
	if Name == NoticeID_Name
		|| Name == ChannelID_Name
		|| Name == Status_Name
		|| Name == Authority_Name
	{
		return true;
	}

	if let Some(Facet) = Name.strip_prefix(Facets_Prefix) {
		return Carrier::NoticeFacet::From_Str(Facet).is_some();
	}

	if let Some(Rest) = Name.strip_prefix(Body_Prefix) {
		return !Rest.is_empty();
	}

	if SLOT_PREFIXES.iter().any(|Prefix| Name.starts_with(Prefix)) {
		return Field_Shape(Name).is_some();
	}

	false
}

/// Validate one column name/shape pair of the canonical slot contract.
pub fn Validate_Column(
	Name: &str,

	Shape: Schema::Shape::SchemaShapeEnum,

	Row_Key: &str,
) -> Result<(), String> {
	if Name == NoticeID_Name {
		if Shape != Schema::Shape::SchemaShapeEnum::Text {
			return Err(format!(
				"derived row `{Row_Key}` slot `NoticeID` must be text, not {}",
				Schema::Shape::Name(Shape)
			));
		}

		return Ok(());
	}

	if Name == ChannelID_Name || Name == Authority_Name {
		if Shape != Schema::Shape::SchemaShapeEnum::Text {
			return Err(format!(
				"derived row `{Row_Key}` slot `{Name}` must be text, not {}",
				Schema::Shape::Name(Shape)
			));
		}

		return Ok(());
	}

	if Name == Status_Name {
		if Shape != Schema::Shape::SchemaShapeEnum::Text {
			return Err(format!(
				"derived row `{Row_Key}` slot `Status` must be text, not {}",
				Schema::Shape::Name(Shape)
			));
		}

		return Ok(());
	}

	if let Some(Facet) = Name.strip_prefix(Facets_Prefix) {
		if Carrier::NoticeFacet::From_Str(Facet).is_none() {
			return Err(format!(
				"derived row `{Row_Key}` facet column `{Name}` names no closed NoticeFacet"
			));
		}

		if Shape != Schema::Shape::SchemaShapeEnum::Text {
			return Err(format!(
				"derived row `{Row_Key}` facet column `{Name}` must be text, not {}",
				Schema::Shape::Name(Shape)
			));
		}

		return Ok(());
	}

	if let Some(Rest) = Name.strip_prefix(Body_Prefix) {
		if Rest.is_empty() {
			return Err(format!(
				"derived row `{Row_Key}` has an unnamed `Body.` column"
			));
		}

		return Ok(());
	}

	if SLOT_PREFIXES.iter().any(|Prefix| Name.starts_with(Prefix)) {
		let Some(Expected) = Field_Shape(Name) else {
			return Err(format!(
				"derived row `{Row_Key}` slot column `{Name}` names no canonical slot field"
			));
		};

		if Expected != Shape {
			return Err(format!(
				"derived row `{Row_Key}` slot column `{Name}` has shape {}, declared {}",
				Schema::Shape::Name(Shape),
				Schema::Shape::Name(Expected)
			));
		}
	}

	Ok(())
}

/// Validate every canonical slot column of one derived row.
pub fn Validate(Row: &Row::DerivedRowType) -> Result<(), String> {
	if !Has_Canonical(Row) {
		return Ok(());
	}

	for Column in &Row.Values {
		if !Is_Canonical(&Column.Name) && !Column.Name.starts_with(Body_Prefix)
		{
			continue;
		}

		Validate_Column(
			&Column.Name,
			Schema::Shape::Of(&Column.Value),
			&Row.Key,
		)?;

		if Column.Name == NoticeID_Name {
			if Row.Column_Text(NoticeID_Name) != Row.Key {
				return Err(format!(
					"derived row `{}` has a NoticeID column `{}` disagreeing with its key",
					Row.Key,
					Row.Column_Text(NoticeID_Name)
				));
			}
		}

		if Column.Name == Status_Name {
			let Text = Row.Column_Text(Status_Name);

			if Carrier::NoticeStatus::From_Str(Text.as_str()).is_none() {
				return Err(format!(
					"derived row `{}` slot `Status` has unknown NoticeStatus `{Text}`",
					Row.Key
				));
			}
		}

		if Column.Name == "Channel.ChannelKind" {
			let Text = Row.Column_Text("Channel.ChannelKind");

			if !Text.is_empty()
				&& Carrier::ChannelKind::From_Str(Text.as_str()).is_none()
			{
				return Err(format!(
					"derived row `{}` slot `Channel.ChannelKind` has unknown ChannelKind `{Text}`",
					Row.Key
				));
			}
		}

		if Column.Name == "Measure.SupportScore" {
			let Text = Row.Column_Text("Measure.SupportScore");

			let Score = Text.parse::<f64>().map_err(|_| {
				format!(
					"derived row `{}` slot `Measure.SupportScore` is not a number: `{Text}`",
					Row.Key
				)
			})?;

			if !Score.is_finite() || !(0.0..=100.0).contains(&Score) {
				return Err(format!(
					"derived row `{}` slot `Measure.SupportScore` is out of range: `{Text}`",
					Row.Key
				));
			}
		}
	}

	for (Numerator, Denominator) in [
		("Measure.Coverage_Numerator", "Measure.Coverage_Denominator"),
		("Measure.Fulfillment_Numerator", "Measure.Fulfillment_Denominator"),
	] {
		if Row.Column_Unsigned(Numerator) > 0
			&& Row.Column_Unsigned(Denominator) == 0
		{
			return Err(format!(
				"derived row `{}` slot `{Numerator}` is positive with a zero `{Denominator}`",
				Row.Key
			));
		}
	}

	Ok(())
}

/// Validate the canonical slot columns of one borrowed decoded row view.
pub fn Validate_View(Row: &Codec::View<'_>) -> Result<(), String> {
	if !Has_Canonical_View(Row) {
		return Ok(());
	}

	for Column in &Row.Values {
		if !Is_Canonical(Column.Name) && !Column.Name.starts_with(Body_Prefix) {
			continue;
		}

		Validate_Column(
			Column.Name,
			Schema::Shape::Of_View(&Column.Value),
			&Row.Key,
		)?;

		let Text = match &Column.Value {
			Codec::Value_View::Text(Text) => *Text,

			_ => "",
		};

		if Column.Name == NoticeID_Name && Text != Row.Key {
			return Err(format!(
				"derived row `{}` has a NoticeID column `{Text}` disagreeing with its key",
				Row.Key
			));
		}

		if Column.Name == Status_Name
			&& Carrier::NoticeStatus::From_Str(Text).is_none()
		{
			return Err(format!(
				"derived row `{}` slot `Status` has unknown NoticeStatus `{Text}`",
				Row.Key
			));
		}

		if Column.Name == "Channel.ChannelKind"
			&& !Text.is_empty()
			&& Carrier::ChannelKind::From_Str(Text).is_none()
		{
			return Err(format!(
				"derived row `{}` slot `Channel.ChannelKind` has unknown ChannelKind `{Text}`",
				Row.Key
			));
		}
	}

	Ok(())
}

fn Push_Text(Out: &mut Vec<Column::DerivedColumn>, Name: &str, Value: &str) {
	if !Value.is_empty() {
		Out.push(Column::DerivedColumn {
			Name: Name.to_string(),

			Value: Value::DerivedValueEnum::Text(Value.to_string()),
		});
	}
}

fn Push_Unsigned(Out: &mut Vec<Column::DerivedColumn>, Name: &str, Value: u64) {
	if Value != 0 {
		Out.push(Column::DerivedColumn {
			Name: Name.to_string(),

			Value: Value::DerivedValueEnum::Unsigned(Value),
		});
	}
}

/// Serialize every canonical Container slot and the Body payload into canonical
/// slot columns.
pub fn Encode(Container: &Row::DerivedContainer) -> Vec<Column::DerivedColumn> {
	let mut Out: Vec<Column::DerivedColumn> = Vec::new();

	Push_Text(&mut Out, NoticeID_Name, &Container.NoticeID);

	Push_Text(&mut Out, ChannelID_Name, &Container.Channel.ChannelID);

	Push_Text(&mut Out, Status_Name, Container.Status.As_Str());

	Push_Text(&mut Out, Authority_Name, &Container.Authority);

	Push_Text(&mut Out, "Rule.Policy", &Container.Rule.Policy);

	Push_Text(&mut Out, "Rule.Guard", &Container.Rule.Guard);

	Push_Text(&mut Out, "Rule.Effect", &Container.Rule.Effect);

	Push_Text(&mut Out, "Rule.Reply", &Container.Rule.Reply);

	Push_Text(&mut Out, "Rule.Tier", &Container.Rule.Tier);

	Push_Text(&mut Out, "Rule.Capability", &Container.Rule.Capability);

	Push_Text(&mut Out, "Origin.Generator", &Container.Origin.Generator);

	Push_Text(
		&mut Out,
		"Origin.Upstream_Version",
		&Container.Origin.Upstream_Version,
	);

	Push_Text(
		&mut Out,
		"Origin.Upstream_Digest",
		&Container.Origin.Upstream_Digest,
	);

	Push_Text(&mut Out, "Origin.Certificate", &Container.Origin.Certificate);

	Push_Text(&mut Out, "Origin.Source", &Container.Origin.Source);

	Push_Unsigned(&mut Out, "Measure.Count", Container.Measure.Count.Value());

	Push_Unsigned(&mut Out, "Measure.Weight", Container.Measure.Weight.Value());

	Push_Unsigned(
		&mut Out,
		"Measure.Disabled",
		Container.Measure.Disabled.Value(),
	);

	if Container.Measure.Support_Score.Value() != 0.0 {
		Push_Text(
			&mut Out,
			"Measure.SupportScore",
			&format!("{}", Container.Measure.Support_Score.Value()),
		);
	}

	Push_Unsigned(
		&mut Out,
		"Measure.Coverage_Numerator",
		Container.Measure.Coverage.Numerator.Value(),
	);

	Push_Unsigned(
		&mut Out,
		"Measure.Coverage_Denominator",
		Container.Measure.Coverage.Denominator.Value(),
	);

	Push_Unsigned(
		&mut Out,
		"Measure.Fulfillment_Numerator",
		Container.Measure.Fulfillment.Numerator.Value(),
	);

	Push_Unsigned(
		&mut Out,
		"Measure.Fulfillment_Denominator",
		Container.Measure.Fulfillment.Denominator.Value(),
	);

	Push_Text(&mut Out, "Context.Session", &Container.Context.Session);

	Push_Text(&mut Out, "Context.Window", &Container.Context.Window);

	Push_Text(&mut Out, "Context.Profile", &Container.Context.Profile);

	Push_Text(&mut Out, "Context.Variant", &Container.Context.Variant);

	Push_Text(&mut Out, "Context.Scope", &Container.Context.Scope);

	let Channel = &Container.Channel;

	Push_Text(&mut Out, "Channel.ChannelKind", Channel.ChannelKind.As_Str());

	Push_Text(&mut Out, "Channel.Route", &Channel.Route);

	Push_Text(&mut Out, "Channel.Table", &Channel.Table);

	Push_Text(&mut Out, "Channel.Dispatch", &Channel.Dispatch);

	Push_Text(&mut Out, "Channel.Policy", &Channel.Policy);

	Push_Text(&mut Out, "Channel.Filter", &Channel.Filter);

	Push_Text(&mut Out, "Channel.Subscriber", &Channel.Subscriber);

	Push_Text(&mut Out, "Channel.Direction", &Channel.Direction);

	Push_Text(&mut Out, "Channel.Scope", &Channel.Scope);

	Push_Text(&mut Out, "Channel.Correlation", &Channel.Correlation);

	Push_Unsigned(&mut Out, "Channel.Sequence", Channel.Sequence);

	Push_Text(&mut Out, "Channel.Retention", &Channel.Retention);

	Push_Text(&mut Out, "Channel.Backpressure", &Channel.Backpressure);

	Push_Text(&mut Out, "Channel.Ack", &Channel.Ack);

	Push_Text(&mut Out, "Channel.Reply", &Channel.Reply);

	Push_Text(&mut Out, "Channel.Wire", &Channel.Wire);

	Push_Text(&mut Out, "Channel.Codec", &Channel.Codec);

	Push_Text(&mut Out, "Channel.Event", &Channel.Event);

	Push_Text(&mut Out, "Channel.Message", &Channel.Message);

	Push_Text(&mut Out, "Channel.Priority", &Channel.Priority);

	Push_Text(&mut Out, "Channel.Ordering", &Channel.Ordering);

	Push_Text(&mut Out, "Channel.Compression", &Channel.Compression);

	Push_Text(&mut Out, "Channel.TransportHint", &Channel.Transport_Hint);

	Push_Text(&mut Out, "Link.Source", &Container.Link.Source);

	Push_Text(&mut Out, "Link.Target", &Container.Link.Target);

	Push_Text(&mut Out, "Link.Relation", &Container.Link.Relation);

	Push_Text(&mut Out, "Link.Label", &Container.Link.Label);

	Push_Text(&mut Out, "Link.PartOf", &Container.Link.Part_Of);

	Push_Text(&mut Out, "Link.Contains", &Container.Link.Contains);

	Push_Text(&mut Out, "Link.Role", &Container.Link.Role);

	Push_Text(&mut Out, "Link.Cardinality", &Container.Link.Cardinality);

	Push_Unsigned(&mut Out, "Link.Order", Container.Link.Order);

	Push_Unsigned(&mut Out, "Link.Weight", Container.Link.Weight);

	Push_Text(&mut Out, "Ability.Capability", &Container.Ability.Capability);

	Push_Text(&mut Out, "Ability.Tier", &Container.Ability.Tier);

	Push_Text(&mut Out, "Ability.Gate", &Container.Ability.Gate);

	Push_Text(&mut Out, "Ability.Authority", &Container.Ability.Authority);

	Push_Text(&mut Out, "View.Kind", &Container.View.Kind);

	Push_Text(&mut Out, "View.Selector", &Container.View.Selector);

	Push_Text(&mut Out, "View.Projection", &Container.View.Projection);

	Push_Text(&mut Out, "View.Owner", &Container.View.Owner);

	Push_Text(&mut Out, "Store.Owner", &Container.Store.Owner);

	Push_Text(&mut Out, "Store.Kind", &Container.Store.Kind);

	Push_Text(&mut Out, "Store.Key", &Container.Store.Key);

	Push_Text(&mut Out, "Store.Shard", &Container.Store.Shard);

	Push_Text(&mut Out, "Store.Version", &Container.Store.Version);

	Push_Text(&mut Out, "Layout.Kind", &Container.Layout.Kind);

	Push_Text(&mut Out, "Layout.Backing", &Container.Layout.Backing);

	Push_Text(&mut Out, "Layout.Cursor", &Container.Layout.Cursor);

	Push_Text(&mut Out, "Layout.Shard", &Container.Layout.Shard);

	Push_Text(&mut Out, "Wire.Codec", &Container.Wire.Codec);

	Push_Text(&mut Out, "Wire.Transport", &Container.Wire.Transport);

	Push_Text(&mut Out, "Wire.Direction", &Container.Wire.Direction);

	Push_Text(&mut Out, "Wire.Framing", &Container.Wire.Framing);

	Push_Text(&mut Out, "Shape.Name", &Container.Shape.Name);

	Push_Text(&mut Out, "Shape.Kind", &Container.Shape.Kind);

	Push_Text(&mut Out, "Shape.Signature", &Container.Shape.Signature);

	Push_Text(&mut Out, "Shape.Pattern", &Container.Shape.Pattern);

	for Facet in &Container.Facets {
		if !Facet.Value.is_empty() {
			Out.push(Column::DerivedColumn {
				Name: format!("{}{}", Facets_Prefix, Facet.Facet.As_Str()),

				Value: Value::DerivedValueEnum::Text(Facet.Value.clone()),
			});
		}
	}

	for Column in &Container.Body.Slots {
		let Name = if Is_Canonical(&Column.Name)
			|| Column.Name.starts_with(Body_Prefix)
		{
			if Column.Name.starts_with(Body_Prefix) {
				Column.Name.clone()
			} else {
				format!("{}{}", Body_Prefix, Column.Name)
			}
		} else {
			Column.Name.clone()
		};

		Out.push(Column::DerivedColumn { Name, Value: Column.Value.clone() });
	}

	Out
}

/// Whether one row carries any canonical slot marker column (`NoticeID`, a slot
/// prefix or a facet prefix).
pub fn Has_Canonical(Row: &Row::DerivedRowType) -> bool {
	Row.Values.iter().any(|Each| {
		Each.Name == NoticeID_Name
			|| Each.Name.starts_with(Facets_Prefix)
			|| SLOT_PREFIXES.iter().any(|Prefix| Each.Name.starts_with(Prefix))
	})
}

/// Whether one borrowed row view carries any canonical slot marker column.
pub fn Has_Canonical_View(Row: &Codec::View<'_>) -> bool {
	Row.Values.iter().any(|Each| {
		Each.Name == NoticeID_Name
			|| Each.Name.starts_with(Facets_Prefix)
			|| SLOT_PREFIXES.iter().any(|Prefix| Each.Name.starts_with(Prefix))
	})
}

/// Rebuild the canonical Container row from a derived row's columns.
pub fn Decode(Row: &Row::DerivedRowType) -> Row::DerivedContainer {
	if Has_Canonical(Row) {
		return Decode_Canonical(Row);
	}

	Decode_Legacy(Row)
}

fn Decode_Canonical(Row: &Row::DerivedRowType) -> Row::DerivedContainer {
	let Text = |Name: &str| Row.Column_Text(Name);

	let Unsigned = |Name: &str| Row.Column_Unsigned(Name) as u64;

	let NoticeID = match Text(NoticeID_Name) {
		Empty if Empty.is_empty() => Row.Key.clone(),

		Present => Present,
	};

	let Status = Carrier::NoticeStatus::From_Str(Text(Status_Name).as_str())
		.unwrap_or(Carrier::NoticeStatus::Enum::Declared);

	let Authority = Text(Authority_Name);

	let Rule = Carrier::RuleFields {
		Policy: Text("Rule.Policy"),

		Guard: Text("Rule.Guard"),

		Effect: Text("Rule.Effect"),

		Reply: Text("Rule.Reply"),

		Tier: Text("Rule.Tier"),

		Capability: Text("Rule.Capability"),
	};

	let Generator = match Text("Origin.Generator") {
		Empty if Empty.is_empty() => Row.Provenance.clone(),

		Present => Present,
	};

	let Upstream_Digest = match Text("Origin.Upstream_Digest") {
		Empty if Empty.is_empty() => Row.Source_Digest.clone(),

		Present => Present,
	};

	let Origin = Carrier::OriginFields {
		Generator,

		Upstream_Version: Text("Origin.Upstream_Version"),

		Upstream_Digest,

		Certificate: Text("Origin.Certificate"),

		Source: Text("Origin.Source"),
	};

	let Weight = Carrier::ContainerWeight::New(Unsigned("Measure.Weight"));

	let Measure = Carrier::ContainerMeasure {
		Unit: Carrier::ContainerUnit::One(),

		Count: Carrier::ContainerCount::New(Unsigned("Measure.Count")),

		Weight,

		Coverage: Carrier::ContainerRatio::Coverage(
			Carrier::ContainerCount::New(Unsigned(
				"Measure.Coverage_Numerator",
			)),
			Carrier::ContainerCount::New(Unsigned(
				"Measure.Coverage_Denominator",
			)),
		),

		Fulfillment: Carrier::ContainerRatio::Fulfillment(
			Carrier::ContainerCount::New(Unsigned(
				"Measure.Fulfillment_Numerator",
			)),
			Carrier::ContainerCount::New(Unsigned(
				"Measure.Fulfillment_Denominator",
			)),
		),

		Support_Score: Carrier::ContainerScore::New(
			Text("Measure.SupportScore").parse::<f64>().unwrap_or(0.0),
			Weight,
		),

		Disabled: Carrier::ContainerCount::New(Unsigned("Measure.Disabled")),
	};

	let Context = Carrier::ContextFields {
		Session: Text("Context.Session"),

		Window: Text("Context.Window"),

		Profile: Text("Context.Profile"),

		Variant: Text("Context.Variant"),

		Scope: Text("Context.Scope"),
	};

	let Link = Carrier::LinkFields {
		Source: Text("Link.Source"),

		Target: Text("Link.Target"),

		Relation: Text("Link.Relation"),

		Label: Text("Link.Label"),

		Part_Of: Text("Link.PartOf"),

		Contains: Text("Link.Contains"),

		Role: Text("Link.Role"),

		Cardinality: Text("Link.Cardinality"),

		Order: Unsigned("Link.Order"),

		Weight: Unsigned("Link.Weight"),
	};

	let Ability = Carrier::AbilityFields {
		Capability: Text("Ability.Capability"),

		Tier: Text("Ability.Tier"),

		Gate: Text("Ability.Gate"),

		Authority: Text("Ability.Authority"),
	};

	let View = Carrier::ViewFields {
		Kind: Text("View.Kind"),

		Selector: Text("View.Selector"),

		Projection: Text("View.Projection"),

		Owner: Text("View.Owner"),
	};

	let Store = Carrier::StoreFields {
		Owner: Text("Store.Owner"),

		Kind: Text("Store.Kind"),

		Key: Text("Store.Key"),

		Shard: Text("Store.Shard"),

		Version: Text("Store.Version"),
	};

	let Layout = Carrier::LayoutFields {
		Kind: Text("Layout.Kind"),

		Backing: Text("Layout.Backing"),

		Cursor: Text("Layout.Cursor"),

		Shard: Text("Layout.Shard"),
	};

	let Wire = Carrier::WireFields {
		Codec: Text("Wire.Codec"),

		Transport: Text("Wire.Transport"),

		Direction: Text("Wire.Direction"),

		Framing: Text("Wire.Framing"),
	};

	let Shape = Carrier::ShapeFields {
		Name: Text("Shape.Name"),

		Kind: Text("Shape.Kind"),

		Signature: Text("Shape.Signature"),

		Pattern: Text("Shape.Pattern"),
	};

	let Channel = Carrier::Channel {
		ChannelKind: Carrier::ChannelKind::From_Str(
			Text("Channel.ChannelKind").as_str(),
		)
		.unwrap_or_default(),

		ChannelID: Text(ChannelID_Name),

		Route: Text("Channel.Route"),

		Table: Text("Channel.Table"),

		Dispatch: Text("Channel.Dispatch"),

		Policy: Text("Channel.Policy"),

		Filter: Text("Channel.Filter"),

		Subscriber: Text("Channel.Subscriber"),

		Direction: Text("Channel.Direction"),

		Scope: Text("Channel.Scope"),

		Correlation: Text("Channel.Correlation"),

		Sequence: Unsigned("Channel.Sequence"),

		Retention: Text("Channel.Retention"),

		Backpressure: Text("Channel.Backpressure"),

		Ack: Text("Channel.Ack"),

		Reply: Text("Channel.Reply"),

		Wire: Text("Channel.Wire"),

		Codec: Text("Channel.Codec"),

		Event: Text("Channel.Event"),

		Message: Text("Channel.Message"),

		Priority: Text("Channel.Priority"),

		Ordering: Text("Channel.Ordering"),

		Compression: Text("Channel.Compression"),

		Transport_Hint: Text("Channel.TransportHint"),
	};

	let mut Facets: Vec<Carrier::FacetRow::Struct> = Vec::new();

	for Column in &Row.Values {
		if let Some(Name) = Column.Name.strip_prefix(Facets_Prefix) {
			if let Some(Facet) = Carrier::NoticeFacet::From_Str(Name) {
				Facets.push(Carrier::FacetRow::Struct {
					ID: format!("{}/{}", NoticeID, Name),

					Facet,

					Subject: NoticeID.clone(),

					Name: Name.to_string(),

					Value: Row.Column_Text(&Column.Name),

					Source: Row.Kind.Name().to_string(),

					Provenance: Row.Provenance.clone(),

					Weight: 1,
				});
			}
		}
	}

	let mut Slots: Vec<Column::DerivedColumn> = Vec::new();

	for Column in &Row.Values {
		if Is_Canonical(&Column.Name) || Column.Name.starts_with(Facets_Prefix)
		{
			continue;
		}

		let Name = Column
			.Name
			.strip_prefix(Body_Prefix)
			.unwrap_or(Column.Name.as_str())
			.to_string();

		Slots.push(Column::DerivedColumn { Name, Value: Column.Value.clone() });
	}

	Row::DerivedContainer::From_Parts(
		NoticeID,
		Row::Body::RowBodyRow { Slots },
		Status,
		Authority,
		Rule,
		Origin,
		Measure,
		Context,
		Link,
		Ability,
		View,
		Store,
		Layout,
		Wire,
		Shape,
		Channel,
		Facets,
	)
}

fn Decode_Legacy(Row: &Row::DerivedRowType) -> Row::DerivedContainer {
	let Facets = Row.Facets();

	Row::DerivedContainer::From_Parts(
		Row.Key.clone(),
		Row.Body(),
		Row.Status(),
		Row.Column_Text("Authority"),
		Carrier::RuleFields {
			Policy: Row.Column_Text("Policy"),

			Guard: Row.Column_Text("Guard"),

			Effect: Row.Column_Text("Effect"),

			Reply: Row.Column_Text("Reply"),

			Tier: Row.Column_Text("Tier"),

			Capability: Row.Column_Text("Capability"),
		},
		Row.Origin(),
		Carrier::ContainerMeasure {
			Unit: Carrier::ContainerUnit::One(),

			Count: Carrier::ContainerCount::New(
				Row.Column_Unsigned("Total") as u64
			),

			Weight: Carrier::ContainerWeight::New(
				Row.Column_Unsigned("Weight") as u64,
			),

			Coverage: Carrier::ContainerRatio::Coverage(
				Carrier::ContainerCount::New(
					Row.Column_Unsigned("Total") as u64
				)
				.Saturating_Sub(Carrier::ContainerCount::New(
					Row.Column_Unsigned("Disabled") as u64,
				)),
				Carrier::ContainerCount::New(
					Row.Column_Unsigned("Total") as u64
				),
			),

			Fulfillment: Carrier::ContainerRatio::default(),

			Support_Score: Carrier::ContainerScore::New(
				Row.Column_Text("SupportScore").parse::<f64>().unwrap_or(0.0),
				Carrier::ContainerWeight::New(
					Row.Column_Unsigned("Weight") as u64
				),
			),

			Disabled: Carrier::ContainerCount::New(
				Row.Column_Unsigned("Disabled") as u64,
			),
		},
		Carrier::ContextFields {
			Session: Row.Column_Text("Session"),

			Window: Row.Column_Text("Window"),

			Profile: Row.Column_Text("Profile"),

			Variant: Row.Column_Text("Variant"),

			Scope: Row.Column_Text("Scope"),
		},
		Carrier::LinkFields {
			Source: Row.Column_Text("Source"),

			Target: Row.Column_Text("Target"),

			Relation: Row.Column_Text("Relation"),

			Label: Row.Column_Text("Label"),

			Part_Of: Row.Column_Text("PartOf"),

			Contains: Row.Column_Text("Contains"),

			Role: Row.Column_Text("Role"),

			Cardinality: Row.Column_Text("Cardinality"),

			Order: Row.Column_Unsigned("Order") as u64,

			Weight: Row.Column_Unsigned("Weight") as u64,
		},
		Carrier::AbilityFields {
			Capability: Row.Column_Text("Capability"),

			Tier: Row.Column_Text("Tier"),

			Gate: Row.Column_Text("Gate"),

			Authority: Row.Column_Text("Authority"),
		},
		Carrier::ViewFields {
			Kind: Row.Column_Text("Kind"),

			Selector: Row.Column_Text("Selector"),

			Projection: Row.Column_Text("Projection"),

			Owner: Row.Column_Text("Owner"),
		},
		Carrier::StoreFields {
			Owner: Row.Column_Text("Owner"),

			Kind: Row.Column_Text("Kind"),

			Key: Row.Column_Text("Key"),

			Shard: Row.Column_Text("Shard"),

			Version: Row.Column_Text("Version"),
		},
		Carrier::LayoutFields {
			Kind: Row.Column_Text("Kind"),

			Backing: Row.Column_Text("Backing"),

			Cursor: Row.Column_Text("Cursor"),

			Shard: Row.Column_Text("Shard"),
		},
		Carrier::WireFields {
			Codec: Row.Column_Text("Codec"),

			Transport: Row.Column_Text("Transport"),

			Direction: Row.Column_Text("Direction"),

			Framing: Row.Column_Text("Framing"),
		},
		Carrier::ShapeFields {
			Name: Row.Column_Text("Name"),

			Kind: Row.Column_Text("Kind"),

			Signature: Row.Column_Text("TypeSignature"),

			Pattern: Row.Column_Text("Pattern"),
		},
		Carrier::Channel {
			ChannelKind: Carrier::ChannelKind::From_Str(
				Row.Column_Text("ChannelKind").as_str(),
			)
			.unwrap_or_default(),

			ChannelID: Row.Column_Text("ChannelID"),

			Route: Row.Column_Text("Route"),

			Table: Row.Column_Text("Table"),

			Dispatch: Row.Column_Text("Dispatch"),

			Policy: Row.Column_Text("Policy"),

			Filter: Row.Column_Text("Filter"),

			Subscriber: Row.Column_Text("Subscriber"),

			Direction: Row.Column_Text("Direction"),

			Scope: Row.Column_Text("Scope"),

			Correlation: Row.Column_Text("Correlation"),

			Sequence: Row.Column_Unsigned("Sequence") as u64,

			Retention: Row.Column_Text("Retention"),

			Backpressure: Row.Column_Text("Backpressure"),

			Ack: Row.Column_Text("Ack"),

			Reply: Row.Column_Text("Reply"),

			Wire: Row.Column_Text("Wire"),

			Codec: Row.Column_Text("Codec"),

			Event: Row.Column_Text("Event"),

			Message: Row.Column_Text("Message"),

			Priority: Row.Column_Text("Priority"),

			Ordering: Row.Column_Text("Ordering"),

			Compression: Row.Column_Text("Compression"),

			Transport_Hint: Row.Column_Text("TransportHint"),
		},
		Facets,
	)
}

use super::{Codec, Column, Row, Schema, Value};
