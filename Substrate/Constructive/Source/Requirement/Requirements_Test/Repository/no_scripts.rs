//! # Constructive::Requirement::Requirements_Test::no_scripts

use std::path::{Path, PathBuf};
use Store::Build::Model;
use crate::Requirement::Declaration::Records::Fn as Records;
use crate::Requirement::Declaration::Table::Spec::Const as Spec;

use crate::Requirement::Requirements_Test::Support::StoreLock::Fn as Store_Lock;
use crate::Requirement::Requirements_Test::Support::Files::Fn as Files;

#[test]
fn Fn() {
	let Root = Path::new(env!("CARGO_MANIFEST_DIR"))
		.join("../..")
		.canonicalize()
		.unwrap_or_else(|_| {
			Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
		});

	let mut All:Vec<std::path::PathBuf> = Vec::new();

	for Base in ["Substrate", "Element"] {
		Files(&Root.join(Base), &mut All);
	}

	let Bad:Vec<String> = All
		.iter()
		.filter(|Path| {
			!B!(Path |> Lossy).replace('\\', "/").contains("/Test/")
		})
		.filter(|Path| {
			matches!(B!(Extension(Path)), Some("py") | Some("mjs"))
		})
		.map(|Path| B!(Path |> Lossy).replace('\\', "/"))
		.collect();

	assert!(Bad.is_empty(), "script helpers present: {Bad:?}");
}
