//! # Constructive::Requirement::Requirements_Test::rerun_if_changed_declared

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");

	let Build = B!(std::fs::read_to_string(Root.join(
		"Element/Rest/Configuration/Build.rs"
	)) |> Default);

	// The build script is a `Compositional::Build` shim: the directive is
	// declared with `Directives.Watch(..)` (rendered as
	// `cargo:rerun-if-changed=` by `Compositional::Build::Lines`), not
	// spelled as a raw `cargo:` line in the file.
	assert!(
		Build.contains("Knowledge.redb")
			&& (Build.contains("Watch(")
				|| Build.contains("rerun-if-changed")),
		"Rest/Build.rs must declare a rerun-if-changed watch on \
		 Knowledge.redb (Directives.Watch or cargo:rerun-if-changed)"
	);
}
