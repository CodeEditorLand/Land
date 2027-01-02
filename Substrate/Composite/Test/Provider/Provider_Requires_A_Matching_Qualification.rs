//! # Composite::Test::Provider::Provider_Requires_A_Matching_Qualification: provider requires a matching qualification

#[test]
fn Fn() {
	let Good = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(Good.Check().is_ok());

	let Parsed = Provider::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Digest(), Good.Digest());

	// An unqualified provider is refused.
	let Unqualified = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::default(),
	);

	assert!(!Unqualified.Is_Qualified());

	assert!(Unqualified.Check().is_err());

	// A qualification for another operation is refused.
	let Mismatched = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Index", "receipt:Archive.Index#1"),
	);

	assert!(Mismatched.Check().is_err());

	// An unnamed implementation is refused.
	let Empty = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(Empty.Check().is_err());

	let Piped_Name = Provider::New(
		"Archive|Store",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(Piped_Name.Check().is_err());

	let Piped_Evidence = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt|split"),
	);

	assert!(Piped_Evidence.Check().is_err());
}

use Composite::Material::Provider::{
	Provider::ProviderProvider as Provider,
	Providers_Qualified::Fn as Providers_Qualified,
	Qualification::ProviderQualification as Qualification,
};
