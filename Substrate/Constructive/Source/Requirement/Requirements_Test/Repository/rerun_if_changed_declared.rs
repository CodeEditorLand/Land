//! # Constructive::Requirement::Requirements_Test::rerun_if_changed_declared: the Rest build watches Knowledge.redb through existing-path directives

#[test]
fn Fn() {
	let Root = TestSupport::Workspace::Root::Fn(env!("CARGO_MANIFEST_DIR"));

	let Build = B!(std::fs::read_to_string(Root.join(
		"Element/Rest/Configuration/Build.rs"
	)) |> Default);

	// The build script is a `Compositional::Build` shim: the store watch is
	// declared with `Directives.Watch_Existing(..)` (rendered as
	// `cargo:rerun-if-changed=` by `Compositional::Build::Lines`), so an
	// absent store is never watched as a missing path, and the directive is
	// not spelled as a raw `cargo:` line in the file.
	assert!(
		Build.contains("Knowledge.redb") && Build.contains("Watch_Existing("),
		"Rest/Build.rs must watch Knowledge.redb through \
		 Directives.Watch_Existing (existing paths only; a missing path reruns \
		 every build)"
	);
}

use std::path::{Path, PathBuf};

use Store::Build::Model;

use crate::Requirement::{
	Declaration::{Records::Fn as Records, Table::Spec::Const as Spec},
	Requirements_Test::Support::{
		Files::Fn as Files,
		StoreLock::Fn as Store_Lock,
	},
};
