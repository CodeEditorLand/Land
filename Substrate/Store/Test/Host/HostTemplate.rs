//! # LibraryStore::Test::HostTemplate: template validation, binding lookup, overload derivation and substitution
//!
//! ## Contract
//!
//! - `Host::Template::Defaults()` MUST declare the active Tauri template and a
//!   Mock overload sharing the same ports, and both MUST validate.
//! - `Host::Template::Binding_For(<Template>, <Port>)` MUST return the bound
//!   expression for a declared port and `None` otherwise.
//! - `Host::Template::Overload(<Template>, <Host>, <Bindings>, <Owner>)` MUST
//!   derive an `Overload` template with the same ports and a valid digest.
//! - `Host::Template::Substitute(<From>, <To>)` MUST derive an active
//!   substitution when `<To>` binds every port and MUST refuse a partial target
//!   (mechanism: `Result`).
//! - `Host::Template::Provider_For(<Template>, <Contract>, <Requires>,
//!   <Tokens>, <Owner>)` MUST equal the Tauri `HostProvider` row.
//! - Refuses unknown state, malformed binding or stale digest (mechanism:
//!   `Result` from `Host::Template::Validate`).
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

use LibraryStore::Host;

#[path = "../Support.rs"]
mod Support;

use Support::Scratch;

#[test]
fn The_Default_Templates_Validate() {
	let Row = Host::Template::Defaults();

	assert_eq!(Row.len(), 2, "the Tauri template and the Mock overload");

	for Each in &Row {
		assert!(
			Host::Template::Validate(Path::new(""), Each).is_ok(),
			"template `{}` validates",
			Each.ID
		);
	}

	assert_eq!(Row[0].ID, "HostTemplate/Tauri/IPC");

	assert_eq!(Row[0].State, "Active");

	assert_eq!(Row[1].ID, "HostTemplate/Mock/IPC");

	assert_eq!(Row[1].State, "Overload");

	assert_eq!(Row[1].Ports, Row[0].Ports);
}

#[test]
fn Binding_For_Resolves_One_Port() {
	let Tauri = Host::Template::Defaults().remove(0);

	assert_eq!(
		Host::Template::Binding_For(&Tauri, "Invoke"),
		Some(
			"globalThis.__TAURI_INTERNALS__?.invoke ?? \
			 globalThis.__TAURI__?.core?.invoke ?? \
			 globalThis.__TAURI__?.invoke"
		)
	);

	assert_eq!(Host::Template::Binding_For(&Tauri, "Missing"), None);
}

#[test]
fn Overload_Derives_Another_Host_From_The_Same_Ports() {
	let Tauri = Host::Template::Defaults().remove(0);

	let Web = Host::Template::Overload(
		&Tauri,
		"Web",
		&[String::from("Invoke=fetch('/invoke')")],
		"Wind/Host/Web",
	);

	assert_eq!(Web.ID, "HostTemplate/Web/IPC");

	assert_eq!(Web.Host, "Web");

	assert_eq!(Web.State, "Overload");

	assert_eq!(Web.Ports, Tauri.Ports);

	assert!(Host::Template::Validate(Path::new(""), &Web).is_ok());
}

#[test]
fn Bad_State_Binding_And_Digest_Are_Refused() {
	let mut Each = Host::Template::Defaults().remove(0);

	Each.State = String::from("Enabled");

	Each.Digest = Host::Template::Digest_For(&Each);

	assert!(Host::Template::Validate(Path::new(""), &Each).is_err());

	let mut Each = Host::Template::Defaults().remove(0);

	Each.Bindings = vec![String::from("Invoke")];

	Each.Digest = Host::Template::Digest_For(&Each);

	assert!(Host::Template::Validate(Path::new(""), &Each).is_err());

	let mut Each = Host::Template::Defaults().remove(0);

	Each.Digest = String::from("0000");

	assert!(Host::Template::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Substitute_Admits_A_Complete_Target_And_Refuses_A_Partial_One() {
	let Row = Host::Template::Defaults();

	let Tauri = Row[0].clone();

	let Mock = Row[1].clone();

	let Swap = Host::Template::Substitute(&Tauri, &Mock)
		.expect("Mock binds every port");

	assert_eq!(Swap.ID, "HostTemplate/Tauri/IPC~Mock");

	assert_eq!(Swap.Contract, "IPC");

	assert_eq!(Swap.From, "Tauri");

	assert_eq!(Swap.To, "Mock");

	assert_eq!(Swap.State, "Active");

	assert!(
		LibraryStore::Host::Substitution::Validate(Path::new(""), &Swap)
			.is_ok(),
		"the derived substitution validates"
	);

	let mut Partial = Mock.clone();

	Partial.Bindings.pop();

	Partial.Digest = Host::Template::Digest_For(&Partial);

	assert!(
		Host::Template::Substitute(&Tauri, &Partial).is_err(),
		"a target missing a port is refused by name"
	);
}

#[test]
fn A_Template_Derives_The_HostProvider_Row() {
	let Tauri = Host::Template::Defaults().remove(0);

	let Base = LibraryStore::Host::Provider::Defaults().remove(0);

	let Derived = Host::Template::Provider_For(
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

	Host::Template::Write(&At, &Host::Template::Defaults())
		.expect("writes templates");

	let Back = Host::Template::Read(&At).expect("reads templates");

	assert_eq!(Back.len(), 2);

	assert_eq!(Back[0].ID, "HostTemplate/Mock/IPC");

	let _ = std::fs::remove_file(&At);
}
