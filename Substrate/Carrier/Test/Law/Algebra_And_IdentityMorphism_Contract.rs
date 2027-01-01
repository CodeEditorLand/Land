//! # Carrier::Test::Law::Algebra_And_IdentityMorphism_Contract: signature and morphism contract
//!
//! ## Contract
//!
//! - Algebra::New carries name, closed carrier sort and typed operations; Arity
//!   equals the declared operation count and Is_Empty is true iff no operation
//!   is declared.
//! - Algebra::default is the empty signature.
//! - IdentityMorphism maps every source carrier value to an equal value for the
//!   same sort.

use Carrier::{
	Algebra,
	Atom,
	IdentityMorphism,
	Morphism,
	OperationFields,
	SchemaFields,
	SchemaSort,
	SortKind,
	ValueSort,
};

#[test]
fn Report_Algebra_Arity_And_Map_Identity_Morphism() {
	let Operation = OperationFields::Struct {
		Name: String::from("Map"),

		Kind: String::from("Morphism"),

		Input: String::from("Value"),

		Output: String::from("Value"),

		Owner: String::from("Carrier"),
	};

	let Signature =
		Algebra::New("Probe", SortKind::Enum::Value, vec![Operation.clone()]);

	assert_eq!(Signature.Name, "Probe");

	assert_eq!(Signature.Sort, SortKind::Enum::Value);

	assert_eq!(Signature.Arity(), 1);

	assert!(!Signature.Is_Empty());

	assert_eq!(Signature.Operations, vec![Operation]);

	let Empty = Algebra::New("Empty", SortKind::Enum::Schema, Vec::new());

	assert_eq!(Empty.Arity(), 0);

	assert!(Empty.Is_Empty());

	assert!(Algebra::default().Is_Empty());

	let Identity = IdentityMorphism::<ValueSort>::default();

	let Value = Atom::Text(String::from("x"));

	assert_eq!(Identity.Map(&Value), Value);

	let Schema = SchemaFields::Struct {
		Name: String::from("ProbeSchema"),

		Columns: vec![String::from("Name")],

		Shape: String::from("ProbeSchema"),

		Version: String::from("1"),
	};

	assert_eq!(IdentityMorphism::<SchemaSort>::default().Map(&Schema), Schema);
}
