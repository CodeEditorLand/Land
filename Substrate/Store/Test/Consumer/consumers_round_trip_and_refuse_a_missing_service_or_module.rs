//! # LibraryStore::Test::Consumer::consumers_round_trip_and_refuse_a_missing_service_or_module: consumers round trip and refuse a missing service or module
//!
//! ## Contract
//!
//! - `Fn` pins the `consumers_round_trip_and_refuse_a_missing_service_or_module` case as authored.

#[test]
fn Fn() {
	let Fixture = Fixture::New("round");

	let Store = Fixture.Store();

	let One = Row(
		"IThing@vs/platform/thing/common/thing.ts",
		"IThing",
		"vs/workbench/contrib/a/browser/a.ts",
		"browser/common",
	);

	assert_eq!(
		One.Key(),
		"IThing@vs/platform/thing/common/thing.ts/vs/workbench/contrib/a/\
		 browser/a.ts"
	);

	LibraryStore::Projection::Consumer::Write(&Store, &[One.clone()])
		.expect("writes the consumer");

	let Rows = LibraryStore::Projection::Consumer::Read(&Store).expect("reads consumers");

	assert_eq!(Rows, vec![One.clone()]);

	let No_Service =
		LibraryStore::Projection::Consumer::Type { Service:String::new(), ..One.clone() };

	assert!(
		LibraryStore::Projection::Consumer::Write(&Store, &[No_Service]).is_err(),
		"a consumer needs a service"
	);

	let No_Module =
		LibraryStore::Projection::Consumer::Type { Module:String::new(), ..One.clone() };

	assert!(
		LibraryStore::Projection::Consumer::Write(&Store, &[No_Module]).is_err(),
		"a consumer needs a module"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
use crate::Support::Projection::Consumer::Row::Fn as Row;
