//! # LibraryStore::Test::Emit::table_template_emits_static_lifetimes: table template emits static lifetimes
//!
//! ## Contract
//!
//! - `Emit::Proxy_Template` MUST emit `Build_All`, its row buffer and the
//!   `Table!` tuple type with explicit `'static` lifetimes so the generated
//!   `const fn` return type is valid.
//! - `Emit::Index_Template` MUST do the same for an empty table.
//! - `Table_Header::Fn` MUST collapse embedded newlines so a long tuple
//!   cannot escape the `//` header comment, and long-tuple empty tables
//!   (`Hook`, `Freeze`) MUST render one-line header and tuple text.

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

	let Text = Emit::Proxy_Template(&Rows)
		.expect("proxy table template must render");

	assert!(
		Text.contains(
			"const fn Build_All() -> [(&'static str, &'static str, &'static str, &'static str); 1] {"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"let mut Out:[(&'static str, &'static str, &'static str, &'static str); 1] = [(\"\", \"\", \"\", \"\"); 1];"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"Tuple = (&'static str, &'static str, &'static str, &'static str),"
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
		Empty.contains(
			"const fn Build_All() -> [(&'static str, &'static str, &'static str, bool); 0] {"
		),

		"{Empty}"
	);

	assert!(
		!Empty.contains("(&str"),

		"elided lifetime leaked into the empty table template: {Empty}"
	);

	let Compact = Emit::Consumer_Template(&[])
		.expect("compact table template must render");

	assert!(
		Compact.contains(
			"pub const ALL:&[(&'static str, &'static str, &'static str, &'static str)] = &[];"
		),

		"{Compact}"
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

	assert_eq!(
		Hooks.lines().take_while(|Line| Line.starts_with("//")).count(),

		19,

		"header lines must stay comments: {Hooks}"
	);

	assert!(
		Hooks.contains(
			"const fn Build_All() -> [(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, u32); 0] {"
		),

		"{Hooks}"
	);

	assert!(
		Hooks.contains(
			"Tuple = (&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, u32),"
		),

		"{Hooks}"
	);

	assert!(
		!Hooks.contains("str,\n&'static"),

		"tuple wrapped in hook template: {Hooks}"
	);

	let Freezes = Emit::Freeze_Template(&[])
		.expect("empty freeze table template must render");

	assert_eq!(
		Freezes.lines().take_while(|Line| Line.starts_with("//")).count(),

		19,

		"header lines must stay comments: {Freezes}"
	);

	assert!(
		Freezes.contains(
			"const fn Build_All() -> [(&'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str, &'static str); 0] {"
		),

		"{Freezes}"
	);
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
