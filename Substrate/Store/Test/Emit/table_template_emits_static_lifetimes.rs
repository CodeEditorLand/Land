//! # LibraryStore::Test::Emit::table_template_emits_static_lifetimes: table template emits static lifetimes
//!
//! ## Contract
//!
//! - `Emit::Proxy_Template` MUST emit `Build_All`, its row buffer and the
//!   `Table!` tuple type with explicit `'static` lifetimes so the generated
//!   `const fn` return type is valid.
//! - `Emit::Index_Template` MUST do the same for an empty table.
//! - `Table_Header::Fn` MUST collapse embedded newlines so a long tuple cannot
//!   escape the header comment, and long-tuple empty tables (`Hook`, `Freeze`)
//!   MUST render one-line header and tuple text.
//! - `Fragment` tables (`Proxies`, `Freezes`) MUST carry a plain `//` header
//!   with no `//!` so they stay valid inside `include!` (rustc E0753).

#[test]
fn Fn() {
	let Rows = vec![LibraryStore::Contract::Proxy::Type {
		ID: String::from("MainThreadCommands"),

		Interface: String::from("MainThreadCommandsShape"),

		Module: String::from("vs/workbench/api/common/extHostCommands"),

		Line: Some(1),

		SourceSHA256: None,

		Side: String::from("both"),

		Derivation: String::from("test"),
	}];

	let Text =
		Emit::Proxy_Template(&Rows).expect("proxy table template must render");

	assert!(
		Text.starts_with("// # Surface::Proxies: the derived Proxies table\n"),
		"proxy template must carry the fragment header: {Text}"
	);

	assert!(
		!Text.contains("//!"),
		"proxy template must not carry inner docs: {Text}"
	);

	assert!(
		Compact(&Text).contains(
			"constfnBuild_All()->[(&'staticstr,&'staticstr,&'staticstr,&'staticstr);1]{"
		),
		"{Text}"
	);

	assert!(
		Compact(&Text).contains(
			"letmutOut:[(&'staticstr,&'staticstr,&'staticstr,&'staticstr);1]=[(\"\",\"\",\"\",\"\");1];"
		),

		"{Text}"
	);

	assert!(
		Compact(&Text).contains(
			"Tuple=(&'staticstr,&'staticstr,&'staticstr,&'staticstr)"
		),
		"{Text}"
	);

	assert!(
		!Text.contains("(&str"),
		"elided lifetime leaked into the table template: {Text}"
	);

	let Empty = Emit::Index_Template(&[])
		.expect("empty index table template must render");

	assert!(
		Compact(&Empty).contains(
			"constfnBuild_All()->[(&'staticstr,&'staticstr,&'staticstr,bool);0]{"
		),
		"{Empty}"
	);

	assert!(
		!Empty.contains("(&str"),
		"elided lifetime leaked into the empty table template: {Empty}"
	);

	let Compact_Text = Emit::Consumer_Template(&[])
		.expect("compact table template must render");

	assert!(
		Compact(&Compact_Text).contains(
			"pubconstALL:&[(&'staticstr,&'staticstr,&'staticstr,&'staticstr)]=&[];"
		),
		"{Compact_Text}"
	);
}

#[test]
fn Long_Tuple() {
	let Header = Emit::Table_Header::Fn(
		"Hooks",
		"(&'static str, &'static str, &'static str, &'static str, &'static str,\n&'static str, u32)",
		"Known",
	);

	assert!(
		Header.lines().all(|Line| Line.starts_with("//")),
		"newline escaped the header comment: {Header}"
	);

	assert!(
		Header.contains(
			"ALL` as `&[(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, u32)]`"
		),

		"{Header}"
	);

	let Hooks = Emit::Hook_Template(&[])
		.expect("empty hook table template must render");

	assert!(
		Hooks.starts_with("//! # Surface::Hooks: the derived Hooks table\n"),
		"hook template must carry module docs: {Hooks}"
	);

	assert_eq!(
		Hooks.lines().take_while(|Line| Line.starts_with("//")).count(),
		19,
		"header lines must stay comments: {Hooks}"
	);

	assert!(
		Compact(&Hooks).contains(
			"constfnBuild_All()->[(&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,u32);0]{"
		),

		"{Hooks}"
	);

	assert!(
		Compact(&Hooks).contains(
			"Tuple=(&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,u32)"
		),

		"{Hooks}"
	);

	assert!(
		!Hooks.contains("str,\n&'static"),
		"tuple wrapped in hook template: {Hooks}"
	);

	let Freezes = Emit::Freeze_Template(&[])
		.expect("empty freeze table template must render");

	assert!(
		Freezes
			.starts_with("// # Surface::Freezes: the derived Freezes table\n"),
		"freeze template must carry the fragment header: {Freezes}"
	);

	assert!(
		!Freezes.contains("//!"),
		"freeze template must not carry inner docs: {Freezes}"
	);

	assert_eq!(
		Freezes.lines().take_while(|Line| Line.starts_with("//")).count(),
		19,
		"header lines must stay comments: {Freezes}"
	);

	assert!(
		Compact(&Freezes).contains(
			"constfnBuild_All()->[(&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr,&'staticstr);0]{"
		),

		"{Freezes}"
	);
}

/// Collapse whitespace so formatting (line wraps) does not hide the token
/// sequence.
fn Compact(Text: &str) -> String {
	Text.chars().filter(|Each| !Each.is_whitespace()).collect()
}

use LibraryStore::{
	Build::Emit,
	Contract::{
		Capability::Type as Capability,
		Composition::Type as Composition,
	},
	Flow::Rail::Type as Rail,
	Projection::Subscription::Type as Subscription,
};
