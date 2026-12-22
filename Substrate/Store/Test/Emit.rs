//! # LibraryStore::Test::Emit: cfg flag emission for compositions and subscriptions
//!
//! ## Contract
//!
//! - `Emit::Cfg_Flags(<Composition>, <Capabilities>) -> String` MUST declare a
//!   `rustc-check-cfg` for every compiled capability with a non-empty feature,
//!   enable a `rustc-cfg` only for capabilities the composition provides, and
//!   MUST omit uncompiled capabilities and empty features.
//! - `Cfg_Flags` MUST return the empty string when no capability is compiled.
//! - `Emit::Cfg_Flags_From(<Rails>, <Subscriptions>) -> String` MUST declare a
//!   check-cfg for every `Cfg` subscription with non-empty detail, enable only
//!   subscriptions whose rail is `On`, and MUST ignore non-`Cfg` consumers and
//!   subscriptions without a rail.
//! - `Cfg_Flags_From` MUST return the empty string when there are no `Cfg`
//!   subscriptions with a detail.
//! - Output MUST end with a newline and list check-cfgs before cfg lines.
//!
//! ## Limits
//!
//! - Covers fixed fixtures; it does not cover duplicate capability ids or
//!   ordering of subscriptions beyond insertion order.
//! - No Cargo invocation or compiled output is tested.
//!
//! Because: emitted cfg lines are consumed by Cargo, so declaring and enabling
//! flags are separate, ordered steps.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use LibraryStore::{
	Capability::Type as Capability,
	Composition::Type as Composition,
	Emit,
	Rail::Type as Rail,
	Subscription::Type as Subscription,
};

fn Capability_Row(
	ID:&str,

	Compiled:bool,

	Feature:&str,

	Tree:&str,
) -> Capability {
	Capability {
		Compiled,

		Feature:String::from(Feature),

		ID:String::from(ID),

		Provided_By:String::from("Store"),

		Tokens:vec![String::from("token")],

		Tree:String::from(Tree),
	}
}

fn Rail_Row(ID:&str, State:&str) -> Rail {
	Rail {
		Digest:String::from("digest"),

		ID:String::from(ID),

		Seq:1,

		State:String::from(State),
	}
}

fn Subscription_Row(
	ID:&str,

	Rail:&str,

	Consumer:&str,

	Detail:&str,
) -> Subscription {
	Subscription {
		Consumer:String::from(Consumer),

		Detail:String::from(Detail),

		ID:String::from(ID),

		Rail:String::from(Rail),
	}
}

#[test]
fn cfg_flags_checks_compiled_capabilities_and_enables_provided_ones() {
	let Composition = Composition {
		Capabilities:vec![String::from("Alpha")],

		ID:String::from("Test"),

		Roots:vec![String::from("delta_tree")],
	};

	let Capabilities = vec![
		Capability_Row("Alpha", true, "alpha", ""),
		Capability_Row("Beta", true, "beta", ""),
		Capability_Row("Delta", true, "delta", "delta_tree"),
		Capability_Row("Gamma", false, "gamma", ""),
		Capability_Row("Empty", true, "", ""),
	];

	let Text = Emit::Cfg_Flags(&Composition, &Capabilities);

	assert_eq!(
		Text,

		[
			"cargo:rustc-check-cfg=cfg(land_cap_alpha)",

			"cargo:rustc-check-cfg=cfg(land_cap_beta)",

			"cargo:rustc-check-cfg=cfg(land_cap_delta)",

			"cargo:rustc-cfg=land_cap_alpha",

			"cargo:rustc-cfg=land_cap_delta",
		]
		.join("\n")
			+ "\n"
	);

	assert!(
		!Text.contains("land_cap_gamma"),

		"an uncompiled capability must not be declared"
	);

	assert!(
		!Text.contains("land_cap_\n") && !Text.contains("cfg(land_cap_)"),

		"an empty feature must not be declared"
	);
}

#[test]
fn cfg_flags_are_empty_without_compiled_capabilities() {

	let Composition = Composition {
		Capabilities:Vec::new(),

		ID:String::from("Empty"),

		Roots:Vec::new(),
	};

	let Capabilities = vec![Capability_Row("Gamma", false, "gamma", "")];

	assert_eq!(Emit::Cfg_Flags(&Composition, &Capabilities), "");

	assert_eq!(Emit::Cfg_Flags(&Composition, &[]), "");
}

#[test]
fn cfg_flags_from_checks_cfg_subscriptions_and_enables_only_on_rails() {

	let Rails = vec![
		Rail_Row("Capability/Alpha", "On"),

		Rail_Row("Capability/Beta", "Off"),

		Rail_Row("Capability/Gamma", "On"),
	];

	let Subscriptions = vec![
		Subscription_Row(
			"cfg:Alpha",

			"Capability/Alpha",

			"Cfg",

			"land_cap_alpha",
		),

		Subscription_Row("cfg:Beta", "Capability/Beta", "Cfg", "land_cap_beta"),

		Subscription_Row(
			"cfg:Missing",

			"Capability/Missing",

			"Cfg",

			"land_cap_missing",
		),

		Subscription_Row(
			"projection:Gamma",

			"Capability/Gamma",

			"Projection",

			"Rails.md",
		),

		Subscription_Row("cfg:Empty", "Capability/Gamma", "Cfg", ""),

		Subscription_Row(
			"cfg:AlphaAgain",

			"Capability/Alpha",

			"Cfg",

			"land_cap_alpha",
		),
	];

	let Text = Emit::Cfg_Flags_From(&Rails, &Subscriptions);

	assert_eq!(
		Text,

		[
			"cargo:rustc-check-cfg=cfg(land_cap_alpha)",

			"cargo:rustc-check-cfg=cfg(land_cap_beta)",

			"cargo:rustc-check-cfg=cfg(land_cap_missing)",

			"cargo:rustc-cfg=land_cap_alpha",
		]
		.join("\n")
			+ "\n"
	);

	assert!(
		!Text.contains("cargo:rustc-cfg=land_cap_beta"),

		"an Off rail must not enable its flag"
	);

	assert!(
		!Text.contains("cargo:rustc-cfg=land_cap_missing"),

		"a subscription without a rail must not enable its flag"
	);

	assert!(!Text.contains("Rails.md"), "a non-Cfg consumer must be ignored");
}

#[test]
fn cfg_flags_from_is_empty_without_cfg_subscriptions() {

	let Rails = vec![Rail_Row("Capability/Alpha", "On")];

	let Subscriptions = vec![
		Subscription_Row(
			"projection:Rails",

			"Capability/Alpha",

			"Projection",

			"Rails.md",
		),

		Subscription_Row("cfg:Empty", "Capability/Alpha", "Cfg", ""),
	];

	assert_eq!(Emit::Cfg_Flags_From(&Rails, &Subscriptions), "");

	assert_eq!(Emit::Cfg_Flags_From(&[], &[]), "");
}

#[test]
fn table_header_strips_markdown_fence() {

	let Text = Emit::Table_Header("Command", "Row", "Known");

	assert!(
		Text.starts_with("// # Surface::Command: the derived Command table\n"),

		"unexpected header: {Text}"
	);

	assert!(Text.contains("`Known(<Key>) -> bool`"), "{Text}");

	assert!(!Text.contains("```"), "fence leaked into header: {Text}");

	assert!(Text.ends_with('\n'), "header must end with one newline");
}

fn Command_Row(ID:&str) -> LibraryStore::Command::Type {

	LibraryStore::Command::Type {
		ID:String::from(ID),

		Module:String::from("Test"),

		Line:Some(1),

		SourceSha256:None,

		Side:String::from("both"),

		Derivation:String::from("test"),
	}
}

#[test]
fn command_registry_keeps_case_colliding_constants_distinct() {

	let Rows = vec![
		Command_Row("GitHub.copilot-chat"),

		Command_Row("github.copilot-chat"),

		Command_Row("github.copilot.chat"),
	];

	let Text =
		Emit::Command_Registry(&Rows).expect("command registry must render");

	assert!(
		Text.contains(
			"pub const GitHub_copilot_chat: &str = \"GitHub.copilot-chat\";"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"pub const github_copilot_chat_2: &str = \"github.copilot-chat\";"
		),

		"{Text}"
	);

	assert!(
		Text.contains(
			"pub const github_copilot_chat_3: &str = \"github.copilot.chat\";"
		),

		"{Text}"
	);

	let Names:Vec<String> = Text
		.lines()
		.filter_map(|Line| {
			let Rest = Line.trim().strip_prefix("pub const ")?;

			let Name = Rest.split(':').next()?;

			Name.contains("copilot").then(|| Name.to_lowercase())
		})
		.collect();

	let Unique:std::collections::HashSet<&String> = Names.iter().collect();

	assert_eq!(
		Names.len(),

		Unique.len(),

		"constants collide case-insensitively: {Names:?}"
	);
}
