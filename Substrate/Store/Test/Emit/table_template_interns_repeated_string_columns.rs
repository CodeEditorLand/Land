//! # LibraryStore::Test::Emit::table_template_interns_repeated_string_columns: table template interns repeated string columns
//!
//! ## Contract
//!
//! - `Emit::Proxy_Template` is deterministic, interns each repeated string
//!   value exactly once, and keeps digest parity with `Emit::Proxy_Registry`,
//!   which preserves every row identity and interface.

#[test]
fn Fn() {
	let Rows = vec![
		LibraryStore::Contract::Proxy::Type {
			ID: String::from("Alpha"),

			Interface: String::from("AlphaShape"),

			Module: String::from("vs/module.ts"),

			Line: Some(1),

			SourceSHA256: None,

			Side: String::from("both"),

			Derivation: String::from("test"),
		},
		LibraryStore::Contract::Proxy::Type {
			ID: String::from("Beta"),

			Interface: String::from("BetaShape"),

			Module: String::from("vs/module.ts"),

			Line: Some(2),

			SourceSHA256: None,

			Side: String::from("both"),

			Derivation: String::from("test"),
		},
		LibraryStore::Contract::Proxy::Type {
			ID: String::from("Gamma"),

			Interface: String::from("GammaShape"),

			Module: String::from("vs/module.ts"),

			Line: Some(3),

			SourceSHA256: None,

			Side: String::from("main"),

			Derivation: String::from("test"),
		},
	];

	let Template = Emit::Proxy_Template(&Rows).expect("proxy template");

	assert_eq!(
		Template,
		Emit::Proxy_Template(&Rows).expect("proxy template again"),
		"proxy template is deterministic"
	);

	let Expanded = Emit::Proxy_Registry(&Rows).expect("proxy registry");

	assert_eq!(
		Expanded,
		Emit::Proxy_Registry(&Rows).expect("proxy registry again"),
		"proxy registry is deterministic"
	);

	for Repeated in ["\"vs/module.ts\"", "\"both\"", "\"main\""] {
		assert_eq!(
			Template.matches(Repeated).count(),
			1,
			"repeated string {Repeated} must be interned once"
		);
	}

	let Digest = Expanded
		.lines()
		.find(|Each| Each.trim_start().starts_with("pub const DIGEST"))
		.expect("expanded digest")
		.split(" = ")
		.nth(1)
		.expect("digest value")
		.trim_end_matches(';');

	assert!(
		Template.contains(Digest),
		"template and registry share the digest: {Template}"
	);

	assert!(
		Template.contains("Table!"),
		"template retains the Table! invocation"
	);

	for Value in [
		"\"Alpha\"",
		"\"Beta\"",
		"\"Gamma\"",
		"\"AlphaShape\"",
		"\"BetaShape\"",
		"\"GammaShape\"",
	] {
		assert!(Expanded.contains(Value), "{Value}");
	}
}

use LibraryStore::Build::Emit;
