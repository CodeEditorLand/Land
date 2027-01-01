//! # Carrier::Test::Ontology::Descriptor_Builds_And_Refuses_Invalid_Rows: TypeDescriptor contract
//!
//! ## Contract
//!
//! - `TypeDescriptor::New` builds a Container row with TypeID = NoticeID and
//!   typed classification; builders add roles/capabilities/parents/aliases/
//!   fields/slots/relations/facets idempotently (no duplicate roles, parents,
//!   aliases or capabilities).
//! - A valid descriptor validates through both `Container::Validate` (body) and
//!   `Validate_Descriptor` (body + identity + facets).
//! - Validation refuses empty TypeID/Name, missing role or capability,
//!   classification/family mismatch, self-parent, duplicate parents/fields/
//!   slots, empty field/slot types, relation source mismatch, empty relation
//!   target and self containment/hierarchy (L1, L4, L5, L7).
//! - `TypeInstance` is the same Container<TypeDescriptorKind> instance row.

use Carrier::{
	Capability,
	Facet,
	FacetRow,
	MetaType,
	NoticeFacet,
	Ontology::Validation::{Validate_Descriptor, Validate_Relation_Row},
	Slot,
	SlotDescriptor,
	TypeCategory,
	TypeDescriptor,
	TypeFamily,
	TypeField,
	TypeInstance,
	TypeRelation,
	TypeRelationRow,
	TypeRole,
};

fn Field(Name: &str, Type: &str) -> TypeField {
	TypeField {
		Name: Name.to_string(),

		Type: Type.to_string(),

		Role: TypeRole::Enum::Subject,

		Required: true,

		Cardinality: 1,

		Facet: NoticeFacet::Enum::Metadata,
	}
}

fn Slot_Descriptor(Slot: Slot::Enum, Type: &str) -> SlotDescriptor {
	SlotDescriptor {
		Slot,

		Type: Type.to_string(),

		Required: true,

		Cardinality: 1,

		Facet: NoticeFacet::Enum::Metadata,
	}
}

fn Probe() -> TypeDescriptor {
	TypeDescriptor::New(
		String::from("Type:Probe"),
		String::from("Probe"),
		TypeFamily::Enum::Structure,
		TypeCategory::Enum::Container,
		MetaType::Enum::Structure,
	)
	.With_Role(TypeRole::Enum::Container)
	.With_Capability(Capability::Enum::Contain)
	.With_Parent(String::from("Type:Base"))
	.With_Alias(String::from("ProbeAlias"))
	.With_Field(Field("Name", "Type:Text"))
	.With_Slot(Slot_Descriptor(Slot::Enum::Body, "Type:Text"))
	.With_Relation(TypeRelationRow::Struct::New(
		String::from("Type:Probe"),
		String::from("Type:Other"),
		TypeRelation::Enum::Contains,
		String::from("contains"),
	))
}

#[test]
fn Build_Descriptor_And_Refuse_Invalid_Rows() {
	let Descriptor = Probe();

	assert_eq!(Descriptor.NoticeID, "Type:Probe");

	assert_eq!(Descriptor.ID_Of(), "Type:Probe");

	assert_eq!(Descriptor.Name_Of(), "Probe");

	assert_eq!(Descriptor.Family_Of(), TypeFamily::Enum::Structure);

	assert_eq!(Descriptor.Category_Of(), TypeCategory::Enum::Container);

	assert_eq!(Descriptor.MetaType_Of(), MetaType::Enum::Structure);

	assert!(Descriptor.Has_Role(TypeRole::Enum::Container));

	assert!(Descriptor.Has_Capability(Capability::Enum::Contain));

	assert_eq!(Descriptor.Relations_Of(TypeRelation::Enum::Contains).len(), 1);

	assert_eq!(Descriptor.Body.Fields.len(), 1);

	assert_eq!(Descriptor.Body.Slots.len(), 1);

	assert!(Descriptor.Body.Aliases.contains(&String::from("ProbeAlias")));

	assert!(Descriptor.Validate().is_ok());

	assert!(Validate_Descriptor(&Descriptor).is_ok());

	let Idempotent = Probe()
		.With_Role(TypeRole::Enum::Container)
		.With_Capability(Capability::Enum::Contain)
		.With_Parent(String::from("Type:Base"))
		.With_Alias(String::from("ProbeAlias"));

	assert_eq!(Idempotent.Body.Roles.len(), 1);

	assert_eq!(Idempotent.Body.Capabilities.len(), 1);

	assert_eq!(Idempotent.Body.Parents.len(), 1);

	assert_eq!(Idempotent.Body.Aliases.len(), 1);

	let mut With_Facet = Probe();

	With_Facet.With_Facet(Facet::From_Body(
		String::from("Facet:Security"),
		FacetRow::Struct {
			ID: String::from("Facet:Security"),
			Facet: NoticeFacet::Enum::Security,
			Subject: String::from("Type:Probe"),
			Name: String::from("Security"),
			Value: String::from("guarded"),
			Source: String::from("Authored"),
			Provenance: String::from("Test"),
			Weight: 1,
		},
	));

	assert!(With_Facet.Facet_Of(NoticeFacet::Enum::Security).is_some());

	assert!(With_Facet.Facet_Of(NoticeFacet::Enum::Audit).is_none());

	assert!(Validate_Descriptor(&With_Facet).is_ok());

	let Instance: TypeInstance = Probe();

	assert_eq!(Instance.NoticeID, "Type:Probe");

	assert!(
		TypeDescriptor::New(
			String::new(),
			String::from("Name"),
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure,
		)
		.With_Role(TypeRole::Enum::Container)
		.With_Capability(Capability::Enum::Contain)
		.Validate()
		.is_err()
	);

	assert!(
		TypeDescriptor::New(
			String::from("Type:EmptyName"),
			String::new(),
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure,
		)
		.With_Role(TypeRole::Enum::Container)
		.With_Capability(Capability::Enum::Contain)
		.Validate()
		.is_err()
	);

	assert!(
		TypeDescriptor::New(
			String::from("Type:NoProfile"),
			String::from("NoProfile"),
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure,
		)
		.Validate()
		.is_err()
	);

	assert!(
		TypeDescriptor::New(
			String::from("Type:RoleOnly"),
			String::from("RoleOnly"),
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure,
		)
		.With_Role(TypeRole::Enum::Container)
		.Validate()
		.is_err()
	);

	assert!(
		TypeDescriptor::New(
			String::from("Type:CapabilityOnly"),
			String::from("CapabilityOnly"),
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure,
		)
		.With_Capability(Capability::Enum::Contain)
		.Validate()
		.is_err()
	);

	assert!(
		TypeDescriptor::New(
			String::from("Type:Mismatch"),
			String::from("Mismatch"),
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Entity,
			MetaType::Enum::Structure,
		)
		.With_Role(TypeRole::Enum::Container)
		.With_Capability(Capability::Enum::Contain)
		.Validate()
		.is_err()
	);

	assert!(
		Probe().With_Parent(String::from("Type:Probe")).Validate().is_err()
	);

	assert!(Probe().With_Field(Field("Name", "Type:Text")).Validate().is_err());

	assert!(
		Probe()
			.With_Slot(Slot_Descriptor(Slot::Enum::Body, "Type:Text"))
			.Validate()
			.is_err()
	);

	assert!(Probe().With_Field(Field("", "Type:Text")).Validate().is_err());

	assert!(Probe().With_Field(Field("Other", "")).Validate().is_err());

	assert!(
		Probe()
			.With_Slot(Slot_Descriptor(Slot::Enum::Wire, ""))
			.Validate()
			.is_err()
	);

	assert!(
		Probe()
			.With_Relation(TypeRelationRow::Struct::New(
				String::from("Other"),
				String::from("Type:Other"),
				TypeRelation::Enum::Contains,
				String::from("wrong-source"),
			))
			.Validate()
			.is_err()
	);

	assert!(
		Probe()
			.With_Relation(TypeRelationRow::Struct::New(
				String::from("Type:Probe"),
				String::new(),
				TypeRelation::Enum::Contains,
				String::from("null-target"),
			))
			.Validate()
			.is_err()
	);

	assert!(
		Validate_Relation_Row(&TypeRelationRow::Struct::New(
			String::from("Type:Probe"),
			String::from("Type:Probe"),
			TypeRelation::Enum::Contains,
			String::from("self"),
		))
		.is_err()
	);

	assert!(
		Validate_Relation_Row(&TypeRelationRow::Struct::New(
			String::from("Type:Probe"),
			String::from("Type:Probe"),
			TypeRelation::Enum::IsA,
			String::from("self"),
		))
		.is_err()
	);

	assert!(
		Validate_Relation_Row(&TypeRelationRow::Struct::New(
			String::from("Type:Probe"),
			String::from("Type:Probe"),
			TypeRelation::Enum::RefersTo,
			String::from("self"),
		))
		.is_ok()
	);

	let Mismatched =
		TypeDescriptor::From_Body(String::from("Other"), Probe().Body);

	assert!(Mismatched.Validate().is_ok());

	assert!(Validate_Descriptor(&Mismatched).is_err());
}
