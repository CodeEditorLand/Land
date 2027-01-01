//! # Carrier::Test::Ontology::Relations_Markers_And_Link_Rows: type relation contract
//!
//! ## Contract
//!
//! - `TypeRelation::Enum` is the canonical closed relation family; labels
//!   round-trip, inverse pairs map both ways, and hierarchy/containment
//!   predicates are exact.
//! - `TypeRelationRow::Struct::New` builds a typed relation row with Source,
//!   Target, Relation and Label; Validate refuses empty Source/Target and self
//!   containment/hierarchy (L7 no null target).
//! - `TypeLink<R> = Link<R>` fixes the relation by marker: `Link<IsA>::New`
//!   builds a row whose Relation_Of is IsA.

use std::collections::BTreeSet;

use Carrier::{
	Contains,
	Describes,
	IsA,
	Issues,
	Link,
	Ontology::Validation::Validate_Relation_Row,
	PartOf,
	Relation,
	RelationKind,
	TypeEdge,
	TypeLink,
	TypeLinkRow,
	TypeRelation,
	TypeRelationRow,
};

#[test]
fn Validate_Relation_Markers_And_Link_Rows() {
	let mut Labels = BTreeSet::new();

	for Relation in TypeRelation::Enum::ALL {
		assert_eq!(
			TypeRelation::Enum::From_Str(Relation.As_Str()),
			Some(*Relation)
		);

		assert!(Labels.insert(Relation.As_Str()));

		if let Some(Inverse) = TypeRelation::Inverse(*Relation) {
			assert_eq!(TypeRelation::Inverse(Inverse), Some(*Relation));
		}
	}

	assert_eq!(TypeRelation::Enum::From_Str(""), None);

	assert_eq!(TypeRelation::Enum::From_Str("Unknown"), None);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::Contains),
		Some(TypeRelation::Enum::PartOf)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::PartOf),
		Some(TypeRelation::Enum::Contains)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::Issues),
		Some(TypeRelation::Enum::Describes)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::Describes),
		Some(TypeRelation::Enum::Issues)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::References),
		Some(TypeRelation::Enum::RefersTo)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::RefersTo),
		Some(TypeRelation::Enum::References)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::Generates),
		Some(TypeRelation::Enum::DerivedFrom)
	);

	assert_eq!(
		TypeRelation::Inverse(TypeRelation::Enum::DerivedFrom),
		Some(TypeRelation::Enum::Generates)
	);

	assert_eq!(TypeRelation::Inverse(TypeRelation::Enum::Owns), None);

	assert!(TypeRelation::Is_Type_Hierarchy(TypeRelation::Enum::IsA));

	assert!(TypeRelation::Is_Type_Hierarchy(TypeRelation::Enum::InstanceOf));

	assert!(!TypeRelation::Is_Type_Hierarchy(TypeRelation::Enum::Contains));

	assert!(TypeRelation::Is_Containment(TypeRelation::Enum::Contains));

	assert!(TypeRelation::Is_Containment(TypeRelation::Enum::PartOf));

	assert!(!TypeRelation::Is_Containment(TypeRelation::Enum::RefersTo));

	let Row = TypeRelationRow::Struct::New(
		String::from("Type:Container"),
		String::from("Type:Notice"),
		TypeRelation::Enum::Contains,
		String::from("contains"),
	);

	assert_eq!(Row.Source, "Type:Container");

	assert_eq!(Row.Target, "Type:Notice");

	assert_eq!(Row.Relation, TypeRelation::Enum::Contains);

	assert_eq!(Row.Label, "contains");

	assert!(Row.Validate().is_ok());

	assert!(
		Validate_Relation_Row(&TypeRelationRow::Struct::New(
			String::new(),
			String::from("Type:Notice"),
			TypeRelation::Enum::Contains,
			String::from("empty-source"),
		))
		.is_err()
	);

	assert!(
		Validate_Relation_Row(&TypeRelationRow::Struct::New(
			String::from("Type:Container"),
			String::new(),
			TypeRelation::Enum::Contains,
			String::from("empty-target"),
		))
		.is_err()
	);

	let Is_A = Link::<IsA>::New(
		String::from("Type:Container"),
		String::from("Type:Structure"),
		String::from("is-a"),
	);

	assert_eq!(Is_A.Relation_Of(), RelationKind::Enum::IsA);

	assert_eq!(<IsA as Relation>::Relation, TypeRelation::Enum::IsA);

	assert_eq!(<Contains as Relation>::Relation, TypeRelation::Enum::Contains);

	assert_eq!(<PartOf as Relation>::Relation, TypeRelation::Enum::PartOf);

	assert_eq!(<Issues as Relation>::Relation, TypeRelation::Enum::Issues);

	assert_eq!(
		<Describes as Relation>::Relation,
		TypeRelation::Enum::Describes
	);

	assert!(Is_A.Validate().is_ok());

	let _Typed_Link: TypeLink<IsA> = Is_A.clone();

	let _Typed_Edge: TypeEdge<IsA> = Is_A.clone();

	let _Row: TypeLinkRow = Is_A.Body.clone();
}
