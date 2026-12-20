//! # Constructive::Test::Static: rail reduction and emitter output
//!
//! ## Contract
//!
//! - `Rail::Reduce(<Capabilities>, <Compositions>, <Routes>, <Composition>,
//!   <Extra>)` MUST mark `Capability/CommandRelay` and `Route/a.b` as `On`, and
//!   `Capability/Window` and `Route/c.d` as `Off` for the fixture composition.
//! - `Emit::Cfg_Flags_From(<Rails>, <Subscriptions>)` MUST emit a check-cfg and
//!   a `rustc-cfg` for an `On` capability and MUST emit no `rustc-cfg` for an
//!   `Off` capability.
//! - `Emit::Route_Registration_For(<Rails>, <Routes>, <Capabilities>)` MUST be
//!   deterministic, MUST contain the routed commands, handlers and the
//!   capability table name, and MUST refuse a route naming an unknown
//!   capability (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses fixed capability, composition, route and subscription fixtures; it
//!   does not cover other compositions or rail kinds.
//! - No generated code is compiled; only its text is asserted.
//!
//! Because: the Build environment reduces rails once and both emitters must
//! read that single reduced source.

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

use Store::{Capability, Composition, Emit, Rail, Route, Subscription};

fn Capabilities() -> Vec<Capability::Type> {
	vec![
		Capability::Type {
			Id:String::from("CommandRelay"),

			Provided_By:String::from("Store"),

			Compiled:true,

			Feature:String::from("command_relay"),

			Tree:String::from("commands"),

			Tokens:Vec::new(),
		},
		Capability::Type {
			Id:String::from("Window"),

			Provided_By:String::from("Store"),

			Compiled:true,

			Feature:String::from("window"),

			Tree:String::from("windows"),

			Tokens:Vec::new(),
		},
	]
}

fn Compositions() -> Vec<Composition::Type> {

	vec![Composition::Type {
		Id:String::from("C"),

		Capabilities:vec![String::from("CommandRelay")],

		Roots:Vec::new(),
	}]
}

fn Routes() -> Vec<Route::Type> {

	vec![
		Route::Type {
			Command:String::from("a.b"),

			Handler:String::from("H"),

			Owner:String::from("Sky"),

			Capability:String::from("CommandRelay"),

			State:String::from("Routed"),
		},

		Route::Type {
			Command:String::from("c.d"),

			Handler:String::from("H2"),

			Owner:String::from("Sky"),

			Capability:String::from("Window"),

			State:String::from("Routed"),
		},
	]
}

fn Subscriptions() -> Vec<Subscription::Type> {

	vec![
		Subscription::Type {
			Id:String::from("cfg:CommandRelay"),

			Rail:String::from("Capability/CommandRelay"),

			Consumer:String::from("Cfg"),

			Detail:String::from("land_cap_command_relay"),
		},

		Subscription::Type {
			Id:String::from("cfg:Window"),

			Rail:String::from("Capability/Window"),

			Consumer:String::from("Cfg"),

			Detail:String::from("land_cap_window"),
		},
	]
}

#[test]
fn the_rails_reduce_and_the_emitters_follow() {

	let Capabilities = Capabilities();

	let Compositions = Compositions();

	let Routes = Routes();

	let (Rails, _) =
		Rail::Reduce(&Capabilities, &Compositions, &Routes, "C", &[])
			.expect("reduces rails");

	let State = |Id:&str| -> String {
		Rails
			.iter()
			.find(|Each| Each.Id == Id)
			.map(|Each| Each.State.clone())
			.unwrap_or_default()
	};

	assert_eq!(State("Capability/CommandRelay"), "On");

	assert_eq!(State("Capability/Window"), "Off");

	assert_eq!(State("Route/a.b"), "On");

	assert_eq!(State("Route/c.d"), "Off");

	let Flags = Emit::Cfg_Flags_From(&Rails, &Subscriptions());

	assert!(
		Flags.contains("cargo:rustc-check-cfg=cfg(land_cap_command_relay)"),

		"{Flags}"
	);

	assert!(
		Flags.contains("cargo:rustc-cfg=land_cap_command_relay"),

		"{Flags}"
	);

	assert!(
		!Flags.contains("cargo:rustc-cfg=land_cap_window"),

		"the Off capability emits no cfg: {Flags}"
	);

	let Text = Emit::Route_Registration_For(&Rails, &Routes, &Capabilities)
		.expect("renders routes");

	let Again = Emit::Route_Registration_For(&Rails, &Routes, &Capabilities)
		.expect("renders routes again");

	assert_eq!(Text, Again, "the emitter is deterministic");

	assert!(Text.contains("\"a.b\""), "{Text}");

	assert!(Text.contains("\"H\""), "{Text}");

	assert!(Text.contains("\"c.d\""), "{Text}");

	assert!(Text.contains("ROUTES_CommandRelay"), "{Text}");
}

#[test]
fn a_route_with_an_unknown_capability_is_refused() {

	let Capabilities = Capabilities();

	let Compositions = Compositions();

	let Routes = vec![Route::Type {
		Command:String::from("bad.route"),

		Handler:String::from("H"),

		Owner:String::from("Sky"),

		Capability:String::from("Absent"),

		State:String::from("Routed"),
	}];

	let (Rails, _) =
		Rail::Reduce(&Capabilities, &Compositions, &Routes, "C", &[])
			.expect("reduces rails");

	assert!(
		Emit::Route_Registration_For(&Rails, &Routes, &Capabilities).is_err(),

		"a route naming an unknown capability is refused"
	);
}
