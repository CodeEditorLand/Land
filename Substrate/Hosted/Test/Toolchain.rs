//! # Hosted::Test::Toolchain: toolchain resolver gates
//!
//! ## Contract
//!
//! - `Version::Parse` MUST read every tool's version stamp shape and render a
//!   normalized `major.minor.patch[-prerelease]`.
//! - `Requirement::Satisfies` MUST handle exact, minimum, channel and any
//!   requirements.
//! - `Table` MUST have one descriptor per `Tool::ALL` entry and every override
//!   name MUST be a registered `Environment::Registry` row.
//! - `Search::Suffixes_From` MUST honour Windows `PATHEXT` and literal names
//!   elsewhere.
//! - `Diagnostic` constructors MUST carry their stable code, severity and
//!   rendered line.
//!
//! ## Limits
//!
//! - Pure parsing, table and diagnostic tests only; no process is spawned.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[test]
fn Version_Parse_Reads_Every_Tool_Stamp() {

	for (Text, Expected) in [
		("v24.22.3", "24.22.3"),

		("cargo 1.90.0 (hash)", "1.90.0"),

		("rustc 1.90.0-nightly (hash)", "1.90.0-nightly"),

		("rustdoc 1.90.0-nightly (hash)", "1.90.0-nightly"),

		("pnpm 12.30.1", "12.30.1"),

		("protoc 3.21.12", "3.21.12"),

		("tauri-cli 2.13.1", "2.13.1"),

		("LLVM version 18.1.8", "18.1.8"),

		("clang version 18.1.8", "18.1.8"),
	] {
		let Parsed = Version::Parse(Text).expect(Text);

		assert_eq!(Parsed.Text(), Expected, "{Text}");
	}

	assert!(Version::Parse("no digits here").is_none());
}

#[test]
fn Requirement_Matches_Exact_Minimum_Channel_And_Any() {

	assert!(Requirement::Exact("24.22.3").Satisfies("24.22.3"));

	assert!(Requirement::Exact("24.22.3").Satisfies("v24.22.3"));

	assert!(!Requirement::Exact("24.22.3").Satisfies("24.22.4"));

	assert!(Requirement::Minimum("1.85").Satisfies("1.90.0"));

	assert!(!Requirement::Minimum("1.90").Satisfies("1.85.0"));

	assert!(Requirement::Channel("nightly").Satisfies("1.90.0-nightly"));

	assert!(!Requirement::Channel("nightly").Satisfies("1.90.0"));

	assert!(Requirement::Any.Satisfies("whatever"));
}

#[test]
fn Table_Has_One_Row_Per_Tool_And_Registered_Overrides() {

	assert_eq!(Table::Rows().len(), Tool::ALL.len());

	for Each in Tool::ALL.iter().copied() {
		let Row = Table::Find(Each).expect("descriptor row");

		assert_eq!(Row.Tool, Each);

		assert!(!Row.Program.is_empty());

		for Name in Row.Overrides.iter().chain(Row.Version_Overrides.iter()) {
			assert!(
				Hosted::Environment::Registry::Find(*Name).is_some(),

				"missing environment registry row {Name}"
			);
		}
	}

	for Text in [
		"cargo",

		"rustc",

		"rustdoc",

		"node",

		"npm",

		"pnpm",

		"linker",

		"protoc",

		"tauri-cli",

		"msvc",

		"llvm",
	] {
		let Found = Tool::From_Str(Text).expect(Text);

		assert_eq!(Found.As_Str(), Text);
	}
}

#[test]
fn Search_Suffixes_Honour_Windows_Path_Ext() {

	assert_eq!(
		Search::Suffixes_From("pnpm", Some(".CMD;.EXE"), true),

		vec![".CMD".to_string(), ".EXE".to_string()]
	);

	assert_eq!(
		Search::Suffixes_From("pnpm", Some(""), true),

		vec![
			".COM".to_string(),

			".EXE".to_string(),

			".BAT".to_string(),

			".CMD".to_string()
		]
	);

	assert_eq!(
		Search::Suffixes_From("pnpm", Some(".EXE"), false),

		vec![String::new()]
	);

	assert_eq!(
		Search::Suffixes_From("pnpm.cmd", Some(".EXE"), true),

		vec![String::new()]
	);

	assert_eq!(
		Search::Suffixes_From("pnpm", Some("CMD;EXE"), true),

		vec![".CMD".to_string(), ".EXE".to_string()]
	);
}

#[test]
fn Diagnostics_Render_Stable_Code_Severity_And_Tool() {

	let Missing =
		Diagnostic::Missing(Tool::Node, "node", &["LAND_NODE_VERSION"]);

	assert_eq!(Missing.Code, Diagnostic::EXECUTABLE_MISSING);

	assert!(Missing.Render().contains("toolchain.executable.missing"));

	assert!(Missing.Render().contains("node"));

	let Mismatch = Diagnostic::Version_Mismatch(
		Tool::Pnpm,

		"12.29.0",

		Requirement::Exact("12.30.1"),
	);

	assert_eq!(Mismatch.Code, Diagnostic::VERSION_MISMATCH);

	assert!(Mismatch.Render().contains("toolchain.version.mismatch"));

	let Failed = Diagnostic::Probe_Failed(Tool::Protoc, "protoc", "exit 1");

	assert_eq!(Failed.Code, Diagnostic::PROBE_FAILED);

	let Override =
		Diagnostic::Override_Invalid(Tool::Cargo, "CARGO", "/missing");

	assert_eq!(Override.Code, Diagnostic::OVERRIDE_INVALID);
}

use Hosted::Environment::Toolchain::{
	Diagnostic,
	Requirement::Requirement,
	Search,
	Table,
	Tool::Tool,
	Version::Version,
};
