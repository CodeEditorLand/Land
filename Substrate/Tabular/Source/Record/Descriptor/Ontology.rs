//! # Tabular::Record::Descriptor::Ontology: the canonical Ontology TypeDescriptor projection of a family declaration
//!
//! ## Contract
//!
//! - `Fn(<Descriptor>) -> Carrier::TypeDescriptor` MUST project one record
//!   family declaration to the canonical Ontology TypeDescriptor Container row:
//!   TypeID `Tabular.Family.<Name>`, Structure/Schema/Structure classification,
//!   Container and Subject roles, Contain/Store/Organize/Observe/Reference
//!   capabilities, one typed `TypeField` per declared field, canonical
//!   Container slot descriptors, a `StoredIn` relation to the family table,
//!   module Subject and schema Source, and typed facets for schema, title,
//!   projection, visibility, event, reads, message, check, key mode, shard and
//!   table.
//! - The projected row MUST pass the Ontology descriptor validation (identity
//!   equals body TypeID, consistent classification, roles/capabilities, typed
//!   fields/slots/ relations and typed facets).
//!
//! ## Limits
//!
//! - Pure projection only; callbacks (Count/IDs/Rows/Eval/Consistent) stay
//!   operations on the declaration (L11), never descriptor fields.

/// Typed metadata inputs of one record family declaration.
#[derive(Debug, Clone, Copy)]
pub struct Inputs {
	/// Family name.
	pub Name: &'static str,

	/// Record schema id.
	pub Schema: &'static str,

	/// Redb table name.
	pub Table: &'static str,

	/// Owning crate path label.
	pub Subject: &'static str,

	/// Knowledge shard label.
	pub Shard: &'static str,

	/// Tables the consistent check reads.
	pub Reads: &'static [&'static str],

	/// Consistent-check message.
	pub Message: &'static str,

	/// Projection title.
	pub Title: &'static str,

	/// Optional projection stem.
	pub Projection: Option<&'static str>,

	/// Visibility label (`Public` or `Internal`).
	pub Visibility: &'static str,

	/// Whether rows are event rows.
	pub Event: bool,

	/// Declared field names in order.
	pub Field: &'static [&'static str],

	/// Derived consistent check id.
	pub Check: &'static str,

	/// Key collection mode label (`Full`, `Summary` or `None`).
	pub Key_Mode: &'static str,
}

/// Project one record family declaration to its canonical Ontology
/// TypeDescriptor Container row.
pub fn Fn(Descriptor: &super::RecordDescriptor) -> Carrier::TypeDescriptor {
	Descriptor.Type.clone()
}

/// Build the canonical Ontology TypeDescriptor Container row from typed family
/// metadata.
pub fn Build(Descriptor: Inputs) -> Carrier::TypeDescriptor {
	let Type_ID = format!("Tabular.Family.{}", Descriptor.Name);

	let Table_Name = Descriptor.Table.to_string();

	let Projection = Descriptor.Projection.unwrap_or("").to_string();

	let Fields: Vec<Carrier::TypeField> = Descriptor
		.Field
		.iter()
		.map(|Name| {
			Carrier::TypeField {
				Name: (*Name).to_string(),

				Type: String::from("Value"),

				Role: Carrier::TypeRole::Enum::Subject,

				Required: true,

				Cardinality: 1,

				Facet: Carrier::NoticeFacet::Enum::Metadata,
			}
		})
		.collect();

	let Slots = vec![
		Carrier::SlotDescriptor {
			Slot: Carrier::Slot::Enum::Identity,

			Type: String::from("NoticeID"),

			Required: true,

			Cardinality: 1,

			Facet: Carrier::NoticeFacet::Enum::Identity,
		},
		Carrier::SlotDescriptor {
			Slot: Carrier::Slot::Enum::Body,

			Type: String::from("TypeDescriptorRow"),

			Required: true,

			Cardinality: 1,

			Facet: Carrier::NoticeFacet::Enum::Metadata,
		},
		Carrier::SlotDescriptor {
			Slot: Carrier::Slot::Enum::Facets,

			Type: String::from("Facets"),

			Required: true,

			Cardinality: 1,

			Facet: Carrier::NoticeFacet::Enum::Facets,
		},
	];

	let Relations = vec![Carrier::TypeRelationRow::Struct {
		Source: Type_ID.clone(),

		Target: format!("Tabular.Table.{}", Table_Name),

		Relation: Carrier::RelationKind::Enum::StoredIn,

		Label: String::from("Table"),

		Role: Carrier::TypeRole::Enum::Container,

		Cardinality: 1,

		Required: true,
	}];

	let Body = Carrier::TypeDescriptorRow::Struct {
		TypeID: Type_ID.clone(),

		Name: Descriptor.Name.to_string(),

		Family: Carrier::TypeFamily::Enum::Structure,

		Category: Carrier::TypeCategory::Enum::Schema,

		MetaType: Carrier::MetaType::Enum::Structure,

		Roles: vec![
			Carrier::TypeRole::Enum::Container,
			Carrier::TypeRole::Enum::Subject,
		],

		Capabilities: vec![
			Carrier::Capability::Enum::Contain,
			Carrier::Capability::Enum::Store,
			Carrier::Capability::Enum::Organize,
			Carrier::Capability::Enum::Observe,
			Carrier::Capability::Enum::Reference,
		],

		Parents: Vec::new(),

		Aliases: Vec::new(),

		Fields,

		Slots,

		Relations,

		Module: Descriptor.Subject.to_string(),

		Source: Descriptor.Schema.to_string(),
	};

	let mut Descriptor_Row =
		Carrier::TypeDescriptor::From_Body(Type_ID.clone(), Body);

	for (Facet, Name, Value) in [
		(
			Carrier::NoticeFacet::Enum::Metadata,
			"Schema",
			Descriptor.Schema.to_string(),
		),
		(
			Carrier::NoticeFacet::Enum::Presentation,
			"Title",
			Descriptor.Title.to_string(),
		),
		(Carrier::NoticeFacet::Enum::Knowledge, "Projection", Projection),
		(
			Carrier::NoticeFacet::Enum::Security,
			"Visibility",
			Descriptor.Visibility.to_string(),
		),
		(
			Carrier::NoticeFacet::Enum::Lifecycle,
			"Event",
			if Descriptor.Event {
				String::from("Event")
			} else {
				String::from("Stored")
			},
		),
		(
			Carrier::NoticeFacet::Enum::Composition,
			"Reads",
			Descriptor.Reads.join(","),
		),
		(
			Carrier::NoticeFacet::Enum::Diagnostics,
			"Message",
			Descriptor.Message.to_string(),
		),
		(
			Carrier::NoticeFacet::Enum::TestEvidence,
			"Check",
			Descriptor.Check.to_string(),
		),
		(
			Carrier::NoticeFacet::Enum::Audit,
			"KeyMode",
			Descriptor.Key_Mode.to_string(),
		),
		(
			Carrier::NoticeFacet::Enum::Observation,
			"Shard",
			Descriptor.Shard.to_string(),
		),
		(Carrier::NoticeFacet::Enum::Buffer, "Table", Table_Name),
	] {
		let Facet_ID = format!("{}/{}", Type_ID, Name);

		let Facet_Row = Carrier::Facet::From_Parts(
			Facet_ID.clone(),
			Carrier::FacetRow::Struct {
				ID: Facet_ID,

				Facet,

				Subject: Type_ID.clone(),

				Name: Name.to_string(),

				Value,

				Source: Descriptor.Subject.to_string(),

				Provenance: String::from("Tabular.Record.Descriptor"),

				Weight: 1,
			},
			Carrier::NoticeStatus::Enum::Verified,
			String::from("Tabular"),
			Carrier::RuleFields::default(),
			Carrier::OriginFields::default(),
			Carrier::ContainerMeasure::default(),
			Carrier::ContextFields::default(),
			Carrier::LinkFields::default(),
			Carrier::AbilityFields::default(),
			Carrier::ViewFields::default(),
			Carrier::StoreFields::default(),
			Carrier::LayoutFields::default(),
			Carrier::WireFields::default(),
			Carrier::ShapeFields::default(),
			Carrier::Channel::default(),
			Carrier::NoFacets,
		);

		Descriptor_Row.With_Facet(Facet_Row);
	}

	Descriptor_Row
}

use redb::TableHandle;
