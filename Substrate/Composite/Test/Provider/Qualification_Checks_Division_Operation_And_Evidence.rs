//! # Composite::Test::Provider::Qualification_Checks_Division_Operation_And_Evidence: qualification checks division, operation and evidence

#[test]
fn Fn() {
	let Good = Qualification::New("Archive/Store", "receipt:Archive.Store#1");

	assert!(Good.Check().is_ok());

	assert!(Qualification::New("Archive/Compose", "r").Check().is_err());

	assert!(Qualification::New("Nowhere/Store", "r").Check().is_err());

	assert!(Qualification::New("Archive", "r").Check().is_err());

	assert!(Qualification::New("Archive/Store", "").Check().is_err());

	assert!(
		Qualification::New("Archive/Store", "receipt|split").Check().is_err()
	);

	let Parsed = Qualification::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Digest(), Good.Digest());
}

use Composite::Material::Provider::{
	Provider::ProviderProvider as Provider,
	Providers_Qualified::Fn as Providers_Qualified,
	Qualification::ProviderQualification as Qualification,
};
