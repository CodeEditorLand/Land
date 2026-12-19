//! # Store::Test::HostTemplate: template validation, binding lookup, overload derivation and substitution
//!
//! ## Contract
//!
//! - `HostTemplate::Defaults()` MUST declare the active Tauri template and a
//!   Mock overload sharing the same ports, and both MUST validate.
//! - `HostTemplate::Binding_For(<Template>, <Port>)` MUST return the bound
//!   expression for a declared port and `None` otherwise.
//! - `HostTemplate::Overload(<Template>, <Host>, <Bindings>, <Owner>)` MUST
//!   derive an `Overload` template with the same ports and a valid digest.
//! - `HostTemplate::Substitute(<From>, <To>)` MUST derive an active
//!   substitution when `<To>` binds every port and MUST refuse a partial target
//!   (mechanism: `Result`).
//! - `HostTemplate::Provider_For(<Template>, <Contract>, <Requires>, <Tokens>,
//!   <Owner>)` MUST equal the Tauri `HostProvider` row.
//! - Refuses unknown state, malformed binding or stale digest (mechanism:
//!   `Result` from `HostTemplate::Validate`).
//!
//! ## Limits
//!
//! - Only the two default templates are exercised; extra overloads and non-IPC
//!   contracts are not covered.
//! - The provider equality check assumes the Tauri provider remains the first
//!   default row.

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

use std::path::Path;

use Store::HostTemplate;

mod Support;

use Support::Scratch;

#[test]
fn The_Default_Templates_Validate() {
	let Row = HostTemplate::Defaults();

	assert_eq!(Row.len(), 2, "the Tauri template and the Mock overload");

	for Each in &Row {
		assert!(
			HostTemplate::Validate(Path::new(""), Each).is_ok(),
			"template `{}` validates",
			Each.Id
		);
	}

	assert_eq!(Row[0].Id, "HostTemplate/Tauri/IPC");

	assert_eq!(Row[0].State, "Active");

	assert_eq!(Row[1].Id, "HostTemplate/Mock/IPC");

	assert_eq!(Row[1].State, "Overload");

	assert_eq!(Row[1].Ports, Row[0].Ports);
}

#[test]
fn Binding_For_Resolves_One_Port() {
	let Tauri = HostTemplate::Defaults().remove(0);

	assert_eq!(
		HostTemplate::Binding_For(&Tauri, "Invoke"),
		Some(
			"globalThis.__TAURI_INTERNALS__?.invoke ?? \
			 globalThis.__TAURI__?.core?.invoke ?? \
			 globalThis.__TAURI__?.invoke"
		)
	);

	assert_eq!(HostTemplate::Binding_For(&Tauri, "Missing"), None);
}

#[test]
fn Overload_Derives_Another_Host_From_The_Same_Ports() {
	let Tauri = HostTemplate::Defaults().remove(0);

	let Web = HostTemplate::Overload(
		&Tauri,
		"Web",
		&[String::from("Invoke=fetch('/invoke')")],
		"Wind/Host/Web",
	);

	assert_eq!(Web.Id, "HostTemplate/Web/IPC");

	assert_eq!(Web.Host, "Web");

	assert_eq!(Web.State, "Overload");

	assert_eq!(Web.Ports, Tauri.Ports);

	assert!(HostTemplate::Validate(Path::new(""), &Web).is_ok());
}

#[test]
fn Bad_State_Binding_And_Digest_Are_Refused() {
	let mut Each = HostTemplate::Defaults().remove(0);

	Each.State = String::from("Enabled");

	Each.Digest = HostTemplate::Digest_For(&Each);

	assert!(HostTemplate::Validate(Path::new(""), &Each).is_err());

	let mut Each = HostTemplate::Defaults().remove(0);

	Each.Bindings = vec![String::from("Invoke")];

	Each.Digest = HostTemplate::Digest_For(&Each);

	assert!(HostTemplate::Validate(Path::new(""), &Each).is_err());

	let mut Each = HostTemplate::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(HostTemplate::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Substitute_Admits_A_Complete_Target_And_Refuses_A_Partial_One() {
	let Row = HostTemplate::Defaults();

	let Tauri = Row[0].clone();

	let Mock = Row[1].clone();

	let Swap =
		HostTemplate::Substitute(&Tauri, &Mock).expect("Mock binds every port");

	assert_eq!(Swap.Id, "HostTemplate/Tauri/IPC~Mock");

	assert_eq!(Swap.Contract, "IPC");

	assert_eq!(Swap.From, "Tauri");

	assert_eq!(Swap.To, "Mock");

	assert_eq!(Swap.State, "Active");

	assert!(
		Store::HostSubstitution::Validate(Path::new(""), &Swap).is_ok(),
		"the derived substitution validates"
	);

	let mut Partial = Mock.clone();

	Partial.Bindings.pop();

	Partial.Digest = HostTemplate::Digest_For(&Partial);

	assert!(
		HostTemplate::Substitute(&Tauri, &Partial).is_err(),
		"a target missing a port is refused by name"
	);
}

#[test]
fn A_Template_Derives_The_HostProvider_Row() {
	let Tauri = HostTemplate::Defaults().remove(0);

	let Base = Store::HostProvider::Defaults().remove(0);

	let Derived = HostTemplate::Provider_For(
		&Tauri,
		&Base.Contract,
		&Base.Requires,
		&Base.Tokens,
		&Base.Owner,
	);

	assert_eq!(
		Derived, Base,
		"the Tauri template and the Tauri provider row are one authority"
	);
}

#[test]
fn Templates_Round_Trip_Through_The_Store() {
	let At = Scratch("host-template");

	HostTemplate::Write(&At, &HostTemplate::Defaults())
		.expect("writes templates");

	let Back = HostTemplate::Read(&At).expect("reads templates");

	assert_eq!(Back.len(), 2);

	assert_eq!(Back[0].Id, "HostTemplate/Tauri/IPC");

	let _ = std::fs::remove_file(&At);
}
