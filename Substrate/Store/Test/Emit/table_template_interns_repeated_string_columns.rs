//! # LibraryStore::Test::Emit::table_template_interns_repeated_string_columns: table template interns repeated string columns
//!
//! ## Contract
//!
//! - `Emit::Proxy_Template` MUST intern every `&'static str` column that repeats
//!   a value into one shared `STRINGS` pool with `u16` index columns, keeping
//!   all-unique string columns inline and preserving row values, row order and
//!   the digest of `Emit::Proxy_Registry`.

#[test]
fn Fn() {
	let Rows = vec![
		LibraryStore::Contract::Proxy::Type {
			ID:String::from("Alpha"),

			Interface:String::from("AlphaShape"),

			Module:String::from("vs/module.ts"),

			Line:Some(1),

			SourceSHA256:None,

			Side:String::from("both"),

			Derivation:String::from("test"),
		},

		LibraryStore::Contract::Proxy::Type {
			ID:String::from("Beta"),

			Interface:String::from("BetaShape"),

			Module:String::from("vs/module.ts"),

			Line:Some(2),

			SourceSHA256:None,

			Side:String::from("both"),

			Derivation:String::from("test"),
		},

		LibraryStore::Contract::Proxy::Type {
			ID:String::from("Gamma"),

			Interface:String::from("GammaShape"),

			Module:String::from("vs/module.ts"),

			Line:Some(3),

			SourceSHA256:None,

			Side:String::from("main"),

			Derivation:String::from("test"),
		},
	];

	let Template = Emit::Proxy_Template(&Rows).expect("proxy template");

	let Expanded = Emit::Proxy_Registry(&Rows).expect("proxy registry");

	assert!(Template.contains("/// Shared string pool for the packed string columns."));

	assert!(Template.contains(
		"const STRINGS:&[&'static str] = &[\n\t\"vs/module.ts\",\n\t\"both\",\n\t\"main\",\n];"
	));

	assert!(Template.contains("const COLUMN_0:&[&'static str] = &["));

	assert!(Template.contains("const COLUMN_1:&[&'static str] = &["));

	assert!(Template.contains("const COLUMN_2:&[u16] = &[\n\t0, 0, 0,\n];"));

	assert!(Template.contains("const COLUMN_3:&[u16] = &[\n\t1, 1, 2,\n];"));

	assert!(Template.contains(
		"Out[Index] = (COLUMN_0[Index], COLUMN_1[Index], Text(STRINGS, COLUMN_2, Index), Text(STRINGS, COLUMN_3, Index));"
	));

	let Digest = Expanded
		.lines()
		.find(|Each| Each.starts_with("pub const DIGEST:&str = "))
		.expect("expanded digest")
		.split(" = ")
		.nth(1)
		.expect("digest value")
		.trim_end_matches(';');

	assert!(Template.contains(&format!("Digest = {Digest},")));

	assert!(Template.contains("Table = Proxies,"));

	assert!(Template.contains("Lookup = Known,"));

	for Value in ["\"Alpha\"", "\"Beta\"", "\"Gamma\"", "\"AlphaShape\"", "\"BetaShape\"", "\"GammaShape\""] {
		assert!(Expanded.contains(Value), "{Value}");
	}
}

use LibraryStore::Build::Emit;
