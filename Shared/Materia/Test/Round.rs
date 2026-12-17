//! Round-trip tests for materials and assemblies.

use Materia::{Assembly, Catalogue::Division, Material};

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
