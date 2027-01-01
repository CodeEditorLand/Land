//! # LibraryStore::Test::Connection::freeze_run_composes_the_pipeline_in_one_transaction: freeze run composes the pipeline in one transaction
//!
//! ## Contract
//!
//! - `Fn` pins the `freeze_run_composes_the_pipeline_in_one_transaction` case
//!   as authored.

#[test]
fn Fn() {
	let At = Scratch("freeze-run");

	let mut Row = LibraryStore::Build::Freeze::Type {
		Derivation: "platform.ts".to_string(),

		Digest: String::new(),

		ID: "macos-arm64-desktop/Platform/vs/base/common/platform/isMacintosh"
			.to_string(),

		Key: "isMacintosh".to_string(),

		Kind: "Platform".to_string(),

		Target: "vs/base/common/platform".to_string(),

		Value: "true".to_string(),

		Variant: "macos-arm64-desktop".to_string(),
	};

	Row.Digest = LibraryStore::Build::Freeze::Digest_For::Fn(&Row);

	LibraryStore::Build::Freeze::Write(&At, &[Row]).expect("write freeze");

	let Out = LibraryStore::Flow::Reducer::Run(&At, "Freeze::Run")
		.expect("run freezer pipeline");

	assert!(Out.contains("lock"), "pipeline reports locks: {Out}");

	let Locks = LibraryStore::Build::Lock::Read(&At).expect("locks");

	assert!(
		Locks.iter().any(|Each| Each.Variant == "macos-arm64-desktop"),
		"the variant lock was sealed: {Locks:?}"
	);

	LibraryStore::Build::Lock::Verify::Fn(&At).expect("sealed lock verifies");

	let _ = std::fs::remove_file(&At);
}

use std::path::PathBuf;

use LibraryStore::Flow::Connection;

use crate::Support::{
	Flow::Connection::Row::Fn as Row,
	Shared::Scratch::Fn as Scratch,
};
