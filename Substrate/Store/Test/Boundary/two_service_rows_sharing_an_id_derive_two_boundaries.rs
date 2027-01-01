//! # LibraryStore::Test::Boundary::two_service_rows_sharing_an_id_derive_two_boundaries: two service rows sharing an id derive two boundaries
//!
//! ## Contract
//!
//! - `Fn` pins the `two_service_rows_sharing_an_id_derive_two_boundaries` case
//!   as authored.

#[test]
fn Fn() {

	let Fixture = Fixture::New("key");

	let Store = Fixture.Store();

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

	let First = "vs/editor/browser/services/codeEditorService.ts";

	let Second = "vs/workbench/contrib/codeEditor/browser/x.ts";

	LibraryStore::Contract::Service::Write(
		&Store,

		&[
			Row("IEditorCancelService", "IEditorCancelService", First),

			Row("IEditorCancelService", "IEditorCancelService", Second),
		],
	)
	.expect("writes services");

	let Derived = LibraryStore::Interface::Boundary::Derive(&Store)
		.expect("derives boundaries");

	assert_eq!(Derived.len(), 2, "one boundary per service row");

	let Keys:bbtree::unsync::BBTreeSet<String> =
		Derived.iter().map(|Each| Each.Service.clone()).collect();

	assert_eq!(
		Keys.len(),

		2,

		"the boundary service keys are distinct: {Keys:?}"
	);

	assert!(
		Keys.contains(&format!("IEditorCancelService@{First}")),

		"the first row key is a boundary: {Keys:?}"
	);

	assert!(
		Keys.contains(&format!("IEditorCancelService@{Second}")),

		"the second row key is a boundary: {Keys:?}"
	);

	LibraryStore::Interface::Boundary::Write(&Store, &Derived)
		.expect("writes boundaries");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Build::Check::Diagnostic::CheckDiagnostic> = Diagnostics
		.iter()
		.filter(|Each| {
			Each.Check == "Boundary_Matches_Derive"
				|| Each.Check == "Every_Boundary_Names_A_Service"
		})
		.collect();

	assert!(Bad.is_empty(), "boundary checks must pass: {Bad:?}");
}

use crate::Support::{
	Interface::Boundary::Row::Fn as Row,
	Shared::Fixture::SharedFixture as Fixture,
};
