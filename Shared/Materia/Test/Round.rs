//! Round-trip tests for materials and assemblies.

use Materia::{
	Assembly, Catalogue::Division, Coordinate::Coordinate, Delta::Delta, Level::Level, Material,
	Predicate::{Contains, Equals, Not, Predicate, Prefix},
	Seal,
};

#[test]
fn Material_Text_Round_Trips() {
	let M =
		Material::New("Seal", Division::Notation, "Seal", "token", "digest");

	let Parsed = Material::Parse(&M.Text()).expect("parse");

	assert_eq!(M, Parsed);
	assert_eq!(M.Digest(), Parsed.Digest());
}

#[test]
fn Assembly_Text_Round_Trips() {
	let mut A = Assembly::New("Cache");

	A.Material("Seal").Nested("Core").Require("clock").Provide("table");

	let Parsed = Assembly::Parse(&A.Normalise().Text()).expect("parse");

	assert_eq!(A.Normalise(), Parsed);
	assert_eq!(A.Digest(), Parsed.Digest());
}

#[test]
fn Seal_Folds_And_Verifies() {
	let Text = Seal::Canonical("one	two\nthree");

	assert_eq!(Text, "one two three");

	let Digest = Seal::Digest_Of(&Text);

	assert!(Seal::Verify(&Text, &Digest));

	assert!(!Seal::Verify("other", &Digest));
}

#[test]
fn Coordinate_Parses_And_Joins() {
	let Root = Coordinate::Parse("/Core/");

	assert!(!Root.Is_Root());

	assert_eq!(Root.Text(), "Core");

	assert_eq!(Root.Depth(), 1);

	let Child = Root.Join("Seal");

	assert_eq!(Child.Text(), "Core/Seal");

	assert_eq!(Coordinate::Parse("Core/Seal"), Child);

	assert_eq!(Child.Digest(), Child.Digest());

	assert!(Coordinate::New(Vec::new()).Is_Root());
}

#[test]
fn Delta_Reverses_And_Reports_Change() {
	let Same = Delta::Between(1, 1);

	assert!(Same.Is_Unchanged());

	assert!(!Same.Changed());

	let Changed = Delta::Between(1, 2);

	assert!(Changed.Changed());

	assert_eq!(
		Changed.Reverse(),
		Delta::Replaced { Before:2, After:1 }
	);

	assert_eq!(Delta::Added(3).Reverse(), Delta::Removed(3));
}

#[test]
fn Predicates_Compose() {
	let Value = "land_cap_window";

	assert!(Equals(Value.to_string()).Matches(Value));

	assert!(Contains("cap_".to_string()).Matches(Value));

	assert!(Prefix("land_".to_string()).Matches(Value));

	assert!(Not(Box::new(Contains("missing".to_string()))).Matches(Value));

	assert!(!Equals("other".to_string()).Matches(Value));
}

#[test]
fn Catalogue_Resolves_Every_Address() {
	let Addresses = Materia::Catalogue::All_Addresses();

	assert_eq!(Addresses.len(), 48);

	assert_eq!(Materia::Catalogue::Count(), 48);

	for Address in &Addresses {
		assert!(Materia::Catalogue::Has(Address));

		assert!(Materia::Catalogue::Resolve(Address).is_some());
	}

	let Division = Materia::Catalogue::Division::Find("Archive").expect("division");

	assert_eq!(Division.Number(), "03");

	assert_eq!(Division.Operations().len(), 4);

	assert_eq!(Division.Addresses().len(), 4);

	assert!(Division.Has_Operation(Division.Operations()[0]));

	assert!(Materia::Catalogue::Address(Division, Division.Operations()[0]).is_some());
}

#[test]
fn Levels_Count_Depth() {
	assert_eq!(Level::Materia.Depth(), 0);

	assert!(Level::Assemblies.Depth() > Level::Materia.Depth());

	assert!(Level::Products.Depth() > Level::Land.Depth());
}
