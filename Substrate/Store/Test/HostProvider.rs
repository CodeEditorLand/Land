//! Host contract and provider validation, port coverage, resolution and the
//! store round-trip.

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

use Store::{HostContract, HostProvider};

mod Support;

use Support::Scratch;

fn Provider() -> HostProvider::Type {
	HostProvider::Defaults()
		.into_iter()
		.next()
		.expect("the Tauri provider is declared")
}

#[test]
fn The_Default_Contract_And_Provider_Validate() {
	let Contract = HostContract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	assert!(HostContract::Validate(Path::new(""), &Contract).is_ok());

	let Each = Provider();

	assert!(HostProvider::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn The_Tauri_Provider_Covers_Every_Contract_Port() {
	let Contract = HostContract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	let Each = Provider();

	let Missing = HostProvider::Missing_Ports(&Contract, &Each).expect("binds");

	assert!(
		Missing.is_empty(),
		"the Tauri provider leaves no port unbound: {Missing:?}"
	);
}

#[test]
fn A_Tampered_Contract_Digest_Is_Refused() {
	let mut Contract = HostContract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Digest = String::from("0000");

	assert!(HostContract::Validate(Path::new(""), &Contract).is_err());

	let mut Contract = HostContract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Operations.clear();

	assert!(HostContract::Validate(Path::new(""), &Contract).is_err());
}

#[test]
fn A_Provider_Refuses_Bad_Bindings_State_And_Digest() {
	let mut Each = Provider();

	Each.Bindings.push(String::from("Invoke=again"));

	assert!(HostProvider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Bindings = vec![String::from("no-equals")];

	assert!(HostProvider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.State = String::from("Gone");

	assert!(HostProvider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Digest = String::from("0000");

	assert!(HostProvider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Contract = String::from("Host/Unknown");

	Each.Digest = HostProvider::Digest_For(&Each);

	assert!(HostProvider::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Resolve_Binds_The_Port_And_Refuses_Ambiguity() {
	let Providers = vec![Provider()];

	let Expr = HostProvider::Resolve("Host/Contract", "Invoke", &Providers)
		.expect("Invoke resolves");

	assert!(
		Expr.contains("__TAURI__"),
		"the Tauri binding is returned: {Expr}"
	);

	let Error = HostProvider::Resolve("Host/Contract", "Teleport", &Providers)
		.expect_err("an unbound port refuses");

	assert!(Error.contains("Teleport"), "the refusal names the port: {Error}");

	let mut Retired = Provider();

	Retired.Id = String::from("Tauri-Old");

	Retired.State = String::from("Retired");

	Retired.Digest = HostProvider::Digest_For(&Retired);

	let Error = HostProvider::Resolve(
		"Host/Contract",
		"Invoke",
		&[Retired.clone(), Provider()],
	)
	.expect("the retired row does not compete");

	assert!(Error.contains("__TAURI__"));

	let Error = HostProvider::Resolve("Host/Contract", "Invoke", &[Retired])
		.expect_err("a retired-only contract has no active provider");

	assert!(
		Error.contains("no active"),
		"the refusal names the missing provider: {Error}"
	);

	let Error = HostProvider::Resolve(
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

#[test]
fn Contract_And_Provider_Round_Trip() {
	let At = Scratch("host-provider");

	HostContract::Write(&At, &HostContract::Defaults())
		.expect("writes contracts");

	HostProvider::Write(&At, &HostProvider::Defaults())
		.expect("writes providers");

	assert_eq!(HostContract::Read(&At).expect("reads contracts").len(), 1);

	let Back = HostProvider::Read(&At).expect("reads providers");

	assert_eq!(Back.len(), 1);

	assert_eq!(Back[0].Id, "Tauri");

	let _ = std::fs::remove_file(&At);
}
