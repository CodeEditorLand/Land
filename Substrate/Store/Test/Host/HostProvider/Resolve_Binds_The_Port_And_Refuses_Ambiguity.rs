//! # LibraryStore::Test::HostProvider::Resolve_Binds_The_Port_And_Refuses_Ambiguity: Resolve Binds The Port And Refuses Ambiguity
//!
//! ## Contract
//!
//! - `Fn` pins the `Resolve_Binds_The_Port_And_Refuses_Ambiguity` case as
//!   authored.

#[test]
fn Fn() {

	let Providers = vec![Provider()];

	let Expr = Host::Dispersion::Provider::Resolve::Fn(
		"Host/Contract",

		"Invoke",

		&Providers,
	)
	.expect("Invoke resolves");

	assert!(
		Expr.contains("__LAND_HOST__"),

		"the bridge host binding is returned: {Expr}"
	);

	let Error = Host::Dispersion::Provider::Resolve::Fn(
		"Host/Contract",

		"Teleport",

		&Providers,
	)
	.expect_err("an unbound port refuses");

	assert!(Error.contains("Teleport"), "the refusal names the port: {Error}");

	let mut Retired = Provider();

	Retired.ID = String::from("Tauri-Old");

	Retired.State = String::from("Retired");

	Retired.Digest = Host::Dispersion::Provider::Digest_For::Fn(&Retired);

	assert!(
		Host::Dispersion::Provider::Resolve::Fn(
			"Host/Contract",

			"Invoke",

			&[Retired.clone(), Provider()],
		)
		.expect("the retired row does not compete")
		.contains("__LAND_HOST__")
	);

	let Error = Host::Dispersion::Provider::Resolve::Fn(
		"Host/Contract",

		"Invoke",

		&[Retired],
	)
	.expect_err("a retired-only contract has no active provider");

	assert!(
		Error.contains("no active"),

		"the refusal names the missing provider: {Error}"
	);

	let Error = Host::Dispersion::Provider::Resolve::Fn(
		"Host/Contract",

		"Invoke",

		&[Provider(), Provider()],
	)
	.expect_err("two active providers refuse");

	assert!(
		Error.contains("active providers"),

		"the refusal names the ambiguity: {Error}"
	);
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::{
	Interface::HostProvider::Provider::Fn as Provider,
	Shared::Scratch::Fn as Scratch,
};
