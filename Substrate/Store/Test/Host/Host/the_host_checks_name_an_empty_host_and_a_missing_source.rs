//! # LibraryStore::Test::Host::the_host_checks_name_an_empty_host_and_a_missing_source: the host checks name an empty host and a missing source
//!
//! ## Contract
//!
//! - `Fn` pins the `the_host_checks_name_an_empty_host_and_a_missing_source`
//!   case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("checks");

	let Store = Fixture.Store();

	// `Check::Run::Fn` reads the active selection, so the scratch store carries
	// the default composition chain.
	LibraryStore::Contract::Capability::Write(
		&Store,
		&LibraryStore::Contract::Capability::Defaults(),
	)
	.expect("writes capabilities");

	LibraryStore::Contract::Composition::Write(
		&Store,
		&LibraryStore::Contract::Composition::Defaults(),
	)
	.expect("writes compositions");

	LibraryStore::Contract::Route::Write(
		&Store,
		&LibraryStore::Contract::Route::Defaults(),
	)
	.expect("writes routes");

	LibraryStore::Contract::Selection::Write(
		&Store,
		&LibraryStore::Contract::Selection::Defaults(),
	)
	.expect("writes selections");

	std::fs::create_dir_all(Fixture.Root.join("tree")).expect("tree");

	std::fs::write(Fixture.Root.join("tree/one.js"), "alpha").expect("file");

	LibraryStore::Interface::Host::Write(
		&Store,
		&[Host("Tauri", "Contents/Resources", ""), Host("Empty", "Out", "")],
	)
	.expect("writes hosts");

	LibraryStore::Interface::Host::Declaration::Entry::Write(
		&Store,
		&[
			Entry("Tauri", "tree/one.js", "one.js", "Disk"),
			Entry("Tauri", "tree/missing.js", "missing.js", "Disk"),
		],
	)
	.expect("writes entries");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad: Vec<&LibraryStore::Build::Check::Diagnostic::CheckDiagnostic> =
		Diagnostics
			.iter()
			.filter(|Each| {
				Each.Check == "Every_Host_Has_An_Entry"
					|| Each.Check == "Every_Host_Entry_Points_At_An_Artefact"
			})
			.collect();

	assert_eq!(Bad.len(), 2, "one empty host and one missing source: {Bad:?}");

	assert!(Bad.iter().any(|Each| {
		Each.Check == "Every_Host_Has_An_Entry" && Each.Subject == "Empty"
	}));

	assert!(Bad.iter().any(|Each| {
		Each.Check == "Every_Host_Entry_Points_At_An_Artefact"
			&& Each.Subject.contains("tree/missing.js")
	}));

	std::fs::write(Fixture.Root.join("tree/missing.js"), "beta").expect("file");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad: Vec<&LibraryStore::Build::Check::Diagnostic::CheckDiagnostic> =
		Diagnostics
			.iter()
			.filter(|Each| {
				Each.Check == "Every_Host_Entry_Points_At_An_Artefact"
			})
			.collect();

	assert!(Bad.is_empty(), "the source exists now: {Bad:?}");
}

use crate::Support::{
	Interface::Host::{Entry::Fn as Entry, Host::Fn as Host},
	Shared::Fixture::Struct as Fixture,
};
