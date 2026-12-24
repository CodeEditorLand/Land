//! # LibraryStore::Test::Export::the_settled_receipt_check_diagnoses_a_missing_receipt_and_passes_with_it: the settled receipt check diagnoses a missing receipt and passes with it
//!
//! ## Contract
//!
//! - `Fn` pins the `the_settled_receipt_check_diagnoses_a_missing_receipt_and_passes_with_it` case as authored.

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
use crate::Support::Interface::Export::Planned::Fn as Planned;
use crate::Support::Interface::Export::Settled::Fn as Settled;

#[test]
fn Fn() {
	let Fixture = Fixture::New("receipt-check");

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

	LibraryStore::Contract::Route::Write(&Store, &LibraryStore::Contract::Route::Defaults())
		.expect("writes routes");

	LibraryStore::Contract::Selection::Write(
		&Store,
		&LibraryStore::Contract::Selection::Defaults(),
	)
	.expect("writes selections");

	LibraryStore::Workflow::Step::Write(&Store, &Planned())
		.expect("writes the pending plan");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Build::Check::Diagnostic::Struct> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Settled_Step_Has_A_Receipt")
		.collect();

	assert!(
		Bad.is_empty(),
		"a plan with a Pending step requires no receipt: {Bad:?}"
	);

	let Steps = Settled();

	LibraryStore::Workflow::Step::Write(&Store, &Steps)
		.expect("writes the settled steps");

	let Rows =
		LibraryStore::Workflow::Step::Read(&Store).expect("reads the settled steps");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Build::Check::Diagnostic::Struct> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Settled_Step_Has_A_Receipt")
		.collect();

	assert_eq!(
		Bad.len(),
		1,
		"a settled plan without a receipt is diagnosed: {Bad:?}"
	);

	let Prefix:String =
		LibraryStore::Workflow::Procedure::Plan_Digest::Fn(&Rows).chars().take(12).collect();

	assert!(
		Bad[0].Message.contains(&Prefix),
		"the diagnostic names the digest prefix `{Prefix}`, got: {}",
		Bad[0].Message
	);

	let Receipt =
		LibraryStore::Workflow::Procedure::Receipt::Fn(&Rows).expect("derives the receipt");

	LibraryStore::Workflow::Receipt::Write(&Store, &[Receipt])
		.expect("writes the receipt");

	let Diagnostics =
		LibraryStore::Build::Check::Run::Fn(&Store).expect("runs checks");

	let Bad:Vec<&LibraryStore::Build::Check::Diagnostic::Struct> = Diagnostics
		.iter()
		.filter(|Each| Each.Check == "Every_Settled_Step_Has_A_Receipt")
		.collect();

	assert!(
		Bad.is_empty(),
		"a settled plan with its receipt is clean: {Bad:?}"
	);
}
