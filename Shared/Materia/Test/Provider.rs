//! Qualification tests for Materia providers (spike 65).

use Materia::{
	Catalogue::Division,
	Check_Providers,
	Material,
	Provider,
	Providers_Qualified,
	Qualification,
};

#[test]
fn Qualification_Checks_Division_Operation_And_Evidence() {
	let Good = Qualification::New("Archive/Store", "receipt:Archive.Store#1");

	assert!(Good.Check().is_ok());

	assert!(Qualification::New("Archive/Compose", "r").Check().is_err());

	assert!(Qualification::New("Nowhere/Store", "r").Check().is_err());

	assert!(Qualification::New("Archive", "r").Check().is_err());

	assert!(Qualification::New("Archive/Store", "").Check().is_err());

	let Parsed = Qualification::Parse(&Good.Text()).expect("parse");

	assert_eq!(Parsed, Good);

	assert_eq!(Parsed.Digest(), Good.Digest());
}

#[test]
fn Provider_Requires_A_Matching_Qualification() {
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
}

#[test]
fn Providers_Qualified_Rejects_Duplicates_And_Unqualified() {
	let One = Provider::New(
		"Archive.Store.Redb",
		"Archive/Store",
		"Shared::Store::Ledger",
		Qualification::New("Archive/Store", "receipt:Archive.Store#1"),
	);

	let Two = Provider::New(
		"Archive.Store.Memory",
		"Archive/Store",
		"Shared::Store::Memory",
		Qualification::New("Archive/Store", "receipt:Archive.Store#2"),
	);

	assert!(Providers_Qualified(&[One.clone(), Two.clone()]).is_ok());

	assert!(Providers_Qualified(&[One.clone(), One.clone()]).is_err());

	let Unqualified = Provider::New(
		"Archive.Store.Memory",
		"Archive/Store",
		"Shared::Store::Memory",
		Qualification::default(),
	);

	assert!(Providers_Qualified(&[One, Unqualified]).is_err());
}

#[test]
fn Check_Providers_Requires_A_Qualified_Provider_Per_Material() {
	let Metrics = Material::New(
		"Metrics",
		Division::Evidence,
		"Measure",
		"sample",
		"series",
	);

	let Seal =
		Material::New("Seal", Division::Notation, "Seal", "token", "digest");

	let Metrics_Provider = Provider::New(
		"Evidence.Measure.Local",
		"Evidence/Measure",
		"Local::Measure",
		Qualification::New(
			"Evidence/Measure",
			&format!("material:{}", Metrics.Digest()),
		),
	);

	let Seal_Provider = Provider::New(
		"Notation.Seal.Sha2",
		"Notation/Seal",
		"sha2::Digest",
		Qualification::New(
			"Notation/Seal",
			&format!("material:{}", Seal.Digest()),
		),
	);

	assert!(
		Check_Providers(
			&[Metrics.clone(), Seal.clone()],
			&[Metrics_Provider.clone(), Seal_Provider.clone()]
		)
		.is_ok()
	);

	assert!(
		Check_Providers(
			&[Metrics.clone(), Seal.clone()],
			&[Metrics_Provider.clone()]
		)
		.is_err()
	);

	let Unqualified = Provider::New(
		"Notation.Seal.Sha2",
		"Notation/Seal",
		"sha2::Digest",
		Qualification::default(),
	);

	assert!(Check_Providers(&[Seal], &[Unqualified]).is_err());
}
