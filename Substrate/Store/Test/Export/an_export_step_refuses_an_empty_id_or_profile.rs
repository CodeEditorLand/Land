//! # LibraryStore::Test::Export::an_export_step_refuses_an_empty_id_or_profile: an export step refuses an empty id or profile
//!
//! ## Contract
//!
//! - `Fn` pins the `an_export_step_refuses_an_empty_id_or_profile` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("identity");

	let Store = Fixture.Store();

	let No_Id = LibraryStore::Workflow::Step::Type { ID:String::new(), ..Step() };

	assert!(
		LibraryStore::Workflow::Step::Write(&Store, &[No_Id]).is_err(),
		"an empty id is refused at write"
	);

	let No_Profile =
		LibraryStore::Workflow::Step::Type { Profile:String::new(), ..Step() };

	assert!(
		LibraryStore::Workflow::Step::Write(&Store, &[No_Profile]).is_err(),
		"an empty profile is refused at write"
	);

	let No_Procedure =
		LibraryStore::Workflow::Step::Type { Procedure:String::new(), ..Step() };

	assert!(
		LibraryStore::Workflow::Step::Write(&Store, &[No_Procedure]).is_err(),
		"an empty procedure is refused at write"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Interface::Export::Step::Fn as Step;
