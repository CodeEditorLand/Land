//! # LibraryStore::Test::Consumer::context_of_maps_each_process_segment: context of maps each process segment
//!
//! ## Contract
//!
//! - `Fn` pins the `context_of_maps_each_process_segment` case as authored.

#[test]
fn Fn() {

	assert_eq!(
		LibraryStore::Projection::Consumer::Context_Of::Fn(
			"vs/platform/x/node/y.ts"
		),

		"node"
	);

	assert_eq!(
		LibraryStore::Projection::Consumer::Context_Of::Fn(
			"vs/code/electron-main/main.ts"
		),

		"electron-main"
	);

	assert_eq!(
		LibraryStore::Projection::Consumer::Context_Of::Fn(
			"vs/code/electron-utility/sharedProcess/sharedProcessMain.ts"
		),

		"electron-utility"
	);

	assert_eq!(
		LibraryStore::Projection::Consumer::Context_Of::Fn(
			"vs/platform/browserView/electron-browser/x.ts"
		),

		"electron-browser"
	);

	assert_eq!(
		LibraryStore::Projection::Consumer::Context_Of::Fn(
			"vs/workbench/api/worker/extensionHostWorkerMain.ts"
		),

		"worker"
	);

	assert_eq!(
		LibraryStore::Projection::Consumer::Context_Of::Fn(
			"vs/workbench/contrib/foo/browser/x.ts"
		),

		"browser/common"
	);
}

use crate::Support::Shared::Fixture::Struct as Fixture;
