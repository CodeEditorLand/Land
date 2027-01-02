//! # Hosted::Derivation::Drift::Test::Report_Stale_Missing_And_Extra_Rows: report stale, missing and extra rows

#[test]
fn Fn() {
	let mut Expected = BBTreeMap::new();

	Expected.insert(String::from("Fresh"), String::from("a"));

	Expected.insert(String::from("Stale"), String::from("b"));

	Expected.insert(String::from("Missing"), String::from("c"));

	let mut Actual = BBTreeMap::new();

	Actual.insert(String::from("Fresh"), String::from("a"));

	Actual.insert(String::from("Stale"), String::from("changed"));

	Actual.insert(String::from("Extra"), String::from("d"));

	let Set = RowSet::New("DerivedTest")
		.With_Expected(Expected)
		.With_Actual(Actual);

	assert_ne!(Set.Expected_Digest(), Set.Actual_Digest());

	let Findings = Verify_Rows(&[Set], "Maintain Test");

	let Kinds: Vec<Kind> = Findings.iter().map(|Each| Each.Kind).collect();

	assert!(Kinds.contains(&Kind::StaleRows));

	assert!(Kinds.contains(&Kind::MissingRows));

	assert!(Kinds.contains(&Kind::ExtraRows));

	assert!(Findings.iter().all(|Each| Each.Regen == "Maintain Test"));
}

use bbtree::unsync::BBTreeMap;

use super::super::Finding::Kind::Enum as Kind;
use super::super::RowSet::{
	Struct as RowSet,
	Verify_Rows::Fn as Verify_Rows,
};
