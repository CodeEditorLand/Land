//! # Composite::Test::Provider::Providers_Qualified_Rejects_Duplicates_And_Unqualified: providers qualified rejects duplicates and unqualified

#[test]
fn Fn() {
	let One = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	assert!(
		Providers_Qualified(&[
			One.clone(),
			Provider::New(
				"Archive.Store.Memory",
				"Archive/Store",
				"Shared::Store::Memory",
				Qualification::New("Archive/Store", "receipt:Archive.Store#2"),
			)
			.clone()
		])
		.is_ok()
	);

	assert!(Providers_Qualified(&[One.clone(), One.clone()]).is_err());

	assert!(
		Providers_Qualified(&[
			One,
			Provider::New(
				"Archive.Store.Memory",
				"Archive/Store",
				"Shared::Store::Memory",
				Qualification::default(),
			)
		])
		.is_err()
	);
}

use Composite::Material::Provider::{
	Provider::ProviderProvider as Provider,
	Providers_Qualified::Fn as Providers_Qualified,
	Qualification::ProviderQualification as Qualification,
};
