//! # Carrier::Test::Ontology::Registry_Resolves_And_Rejects_Cycles: TypeRegistry contract
//!
//! ## Contract
//!
//! - `TypeRegistry` is one Container view over descriptors keyed by TypeID:
//!   Register replaces the same TypeID (one owner), Get/Contains/Len/Is_Empty/
//!   Type_IDs and the typed By_* views reflect exactly the registered rows.
//! - `Validate` accepts a registry whose descriptors are valid and whose
//!   parents and relation targets resolve.
//! - `Validate` refuses unresolved parents, unresolved relation targets, and
//!   cyclic hierarchy/containment edges (L2, L4).
//! - An empty registry is valid and empty.

use Carrier::{
	Capability,
	MetaType,
	TypeCategory,
	TypeDescriptor,
	TypeFamily,
	TypeRegistry,
	TypeRelation,
	TypeRelationRow,
	TypeRole,
};

fn Descriptor(
	TypeID: &str,

	Name: &str,

	Family: TypeFamily::Enum,

	Category: TypeCategory::Enum,

	MetaType: MetaType::Enum,

	Role: TypeRole::Enum,

	Capability_Value: Capability::Enum,
) -> TypeDescriptor {
	TypeDescriptor::New(
		TypeID.to_string(),
		Name.to_string(),
		Family,
		Category,
		MetaType,
	)
	.With_Role(Role)
	.With_Capability(Capability_Value)
}

fn Container_Type() -> TypeDescriptor {
	Descriptor(
		"Type:Container",
		"Container",
		TypeFamily::Enum::Structure,
		TypeCategory::Enum::Container,
		MetaType::Enum::Structure,
		TypeRole::Enum::Container,
		Capability::Enum::Contain,
	)
	.With_Relation(TypeRelationRow::Struct::New(
		String::from("Type:Container"),
		String::from("Type:Notice"),
		TypeRelation::Enum::Contains,
		String::from("contains"),
	))
}

fn Notice_Type() -> TypeDescriptor {
	Descriptor(
		"Type:Notice",
		"Notice",
		TypeFamily::Enum::Information,
		TypeCategory::Enum::Notice,
		MetaType::Enum::Information,
		TypeRole::Enum::Subject,
		Capability::Enum::Notify,
	)
}

#[test]
fn Resolve_Registry_And_Reject_Cycles() {
	let Empty = TypeRegistry::New();

	assert!(Empty.Is_Empty());

	assert_eq!(Empty.Len(), 0);

	assert!(Empty.Validate().is_ok());

	let mut Registry =
		TypeRegistry::From_Descriptors(vec![Container_Type(), Notice_Type()]);

	assert_eq!(Registry.Len(), 2);

	assert!(!Registry.Is_Empty());

	assert!(Registry.Contains(&String::from("Type:Container")));

	assert!(Registry.Contains(&String::from("Type:Notice")));

	assert!(!Registry.Contains(&String::from("Type:Missing")));

	assert_eq!(
		Registry
			.Get(&String::from("Type:Container"))
			.map(|Each| Each.Name_Of()),
		Some("Container")
	);

	assert!(Registry.Get(&String::from("Type:Missing")).is_none());

	assert_eq!(Registry.Descriptors().len(), 2);

	assert!(Registry.Type_IDs().contains(&String::from("Type:Container")));

	assert_eq!(Registry.By_Family(TypeFamily::Enum::Structure).len(), 1);

	assert_eq!(Registry.By_Family(TypeFamily::Enum::Information).len(), 1);

	assert_eq!(Registry.By_Category(TypeCategory::Enum::Notice).len(), 1);

	assert_eq!(Registry.By_MetaType(MetaType::Enum::Information).len(), 1);

	assert_eq!(Registry.By_Role(TypeRole::Enum::Container).len(), 1);

	assert_eq!(Registry.By_Capability(Capability::Enum::Notify).len(), 1);

	assert!(Registry.Validate().is_ok());

	Registry.Register(Descriptor(
		"Type:Container",
		"ContainerRenamed",
		TypeFamily::Enum::Structure,
		TypeCategory::Enum::Container,
		MetaType::Enum::Structure,
		TypeRole::Enum::Container,
		Capability::Enum::Contain,
	));

	assert_eq!(Registry.Len(), 2);

	assert_eq!(
		Registry
			.Get(&String::from("Type:Container"))
			.map(|Each| Each.Name_Of()),
		Some("ContainerRenamed")
	);

	assert!(Registry.Validate().is_ok());

	let Orphan = TypeRegistry::From_Descriptors(vec![
		Descriptor(
			"Type:Orphan",
			"Orphan",
			TypeFamily::Enum::Structure,
			TypeCategory::Enum::Container,
			MetaType::Enum::Structure,
			TypeRole::Enum::Container,
			Capability::Enum::Contain,
		)
		.With_Parent(String::from("Type:Missing")),
	]);

	assert!(Orphan.Validate().is_err());

	let Unresolved_Target = TypeRegistry::From_Descriptors(vec![
		Container_Type().With_Relation(TypeRelationRow::Struct::New(
			String::from("Type:Container"),
			String::from("Type:Missing"),
			TypeRelation::Enum::RefersTo,
			String::from("missing"),
		)),
		Notice_Type(),
	]);

	assert!(Unresolved_Target.Validate().is_err());

	let Cyclic = TypeRegistry::From_Descriptors(vec![
		Container_Type(),
		Notice_Type().With_Relation(TypeRelationRow::Struct::New(
			String::from("Type:Notice"),
			String::from("Type:Container"),
			TypeRelation::Enum::Contains,
			String::from("cycle"),
		)),
	]);

	assert!(Cyclic.Validate().is_err());

	let Hierarchy_Cycle = TypeRegistry::From_Descriptors(vec![
		Container_Type().With_Relation(TypeRelationRow::Struct::New(
			String::from("Type:Container"),
			String::from("Type:Notice"),
			TypeRelation::Enum::IsA,
			String::from("is-a"),
		)),
		Notice_Type().With_Relation(TypeRelationRow::Struct::New(
			String::from("Type:Notice"),
			String::from("Type:Container"),
			TypeRelation::Enum::IsA,
			String::from("is-a"),
		)),
	]);

	assert!(Hierarchy_Cycle.Validate().is_err());
}
