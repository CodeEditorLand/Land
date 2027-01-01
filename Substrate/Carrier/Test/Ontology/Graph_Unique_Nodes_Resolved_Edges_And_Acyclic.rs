//! # Carrier::Test::Ontology::Graph_Unique_Nodes_Resolved_Edges_And_Acyclic: TypeGraph contract
//!
//! ## Contract
//!
//! - `TypeGraph::From_Registry` projects descriptor nodes and their relation
//!   edges; Descriptor/Outgoing/Incoming resolve by TypeID.
//! - `Validate` refuses duplicate descriptor nodes, unresolved relation
//!   endpoints, self containment/hierarchy and cyclic containment/hierarchy
//!   edges; non-containment cycles are allowed (L4).
//! - `Is_Acyclic` is the shared DFS cycle law over typed edges.
//! - An empty graph is valid.

use Carrier::{
	Capability,
	MetaType,
	Ontology::Validation::Is_Acyclic,
	TypeCategory,
	TypeDescriptor,
	TypeFamily,
	TypeGraph,
	TypeRegistry,
	TypeRelation,
	TypeRelationRow,
	TypeRole,
};

fn Descriptor(
	TypeID: &str,

	Family: TypeFamily::Enum,

	Category: TypeCategory::Enum,

	MetaType_Value: MetaType::Enum,

	Role: TypeRole::Enum,

	Capability_Value: Capability::Enum,
) -> TypeDescriptor {
	TypeDescriptor::New(
		TypeID.to_string(),
		TypeID.to_string(),
		Family,
		Category,
		MetaType_Value,
	)
	.With_Role(Role)
	.With_Capability(Capability_Value)
}

fn Container_Type() -> TypeDescriptor {
	Descriptor(
		"Type:Container",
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
		TypeFamily::Enum::Information,
		TypeCategory::Enum::Notice,
		MetaType::Enum::Information,
		TypeRole::Enum::Subject,
		Capability::Enum::Notify,
	)
}

#[test]
fn Build_Graph_With_Unique_Nodes_Resolved_Edges_And_Acyclic() {
	let Empty = TypeGraph::New();

	assert!(Empty.Validate().is_ok());

	assert!(Empty.Descriptor(&String::from("Type:Container")).is_none());

	assert!(Empty.Outgoing(&String::from("Type:Container")).is_empty());

	assert!(Empty.Incoming(&String::from("Type:Notice")).is_empty());

	let Registry =
		TypeRegistry::From_Descriptors(vec![Container_Type(), Notice_Type()]);

	let Graph = Registry.Graph();

	assert_eq!(Graph.Body.Descriptors.len(), 2);

	assert_eq!(Graph.Body.Relations.len(), 1);

	assert!(Graph.Descriptor(&String::from("Type:Container")).is_some());

	assert!(Graph.Descriptor(&String::from("Type:Notice")).is_some());

	assert_eq!(Graph.Outgoing(&String::from("Type:Container")).len(), 1);

	assert_eq!(
		Graph.Outgoing(&String::from("Type:Container"))[0].Target,
		"Type:Notice"
	);

	assert_eq!(Graph.Incoming(&String::from("Type:Notice")).len(), 1);

	assert_eq!(
		Graph.Incoming(&String::from("Type:Notice"))[0].Source,
		"Type:Container"
	);

	assert!(Graph.Validate().is_ok());

	let mut Duplicate = Graph.clone();

	Duplicate.Add_Descriptor(Notice_Type());

	assert!(Duplicate.Validate().is_err());

	let mut Unresolved = Graph.clone();

	Unresolved.Add_Relation(TypeRelationRow::Struct::New(
		String::from("Type:Container"),
		String::from("Type:Missing"),
		TypeRelation::Enum::RefersTo,
		String::from("missing"),
	));

	assert!(Unresolved.Validate().is_err());

	let mut Self_Relation = Graph.clone();

	Self_Relation.Add_Relation(TypeRelationRow::Struct::New(
		String::from("Type:Container"),
		String::from("Type:Container"),
		TypeRelation::Enum::Contains,
		String::from("self"),
	));

	assert!(Self_Relation.Validate().is_err());

	let mut Cyclic = Graph.clone();

	Cyclic.Add_Relation(TypeRelationRow::Struct::New(
		String::from("Type:Notice"),
		String::from("Type:Container"),
		TypeRelation::Enum::Contains,
		String::from("cycle"),
	));

	assert!(Cyclic.Validate().is_err());

	let mut Non_Containment_Cycle = Graph.clone();

	Non_Containment_Cycle.Add_Relation(TypeRelationRow::Struct::New(
		String::from("Type:Notice"),
		String::from("Type:Container"),
		TypeRelation::Enum::RefersTo,
		String::from("refers"),
	));

	assert!(Non_Containment_Cycle.Validate().is_ok());

	assert!(Is_Acyclic(&[]));

	assert!(Is_Acyclic(&[(String::from("A"), String::from("B"))]));

	assert!(!Is_Acyclic(&[
		(String::from("A"), String::from("B")),
		(String::from("B"), String::from("A"))
	]));

	assert!(!Is_Acyclic(&[(String::from("A"), String::from("A"))]));
}
