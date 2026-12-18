//! HostTemplate: validation, binding lookup, overload derivation and the
//! store round-trip.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::HostTemplate;

mod Support;

use Support::Scratch;

#[test]
fn The_Default_Templates_Validate() {
	let Rows = HostTemplate::Defaults();

	assert_eq!(Rows.len(), 2, "the Tauri template and the Mock overload");

	for Each in &Rows {
		assert!(
			HostTemplate::Validate(Path::new(""), Each).is_ok(),
			"template `{}` validates",
			Each.Id
		);
	}

	assert_eq!(Rows[0].Id, "HostTemplate/Tauri/IPC");

	assert_eq!(Rows[0].State, "Active");

	assert_eq!(Rows[1].Id, "HostTemplate/Mock/IPC");

	assert_eq!(Rows[1].State, "Overload");

	assert_eq!(Rows[1].Ports, Rows[0].Ports);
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
	let Rows = HostTemplate::Defaults();

	let Tauri = Rows[0].clone();

	let Mock = Rows[1].clone();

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
