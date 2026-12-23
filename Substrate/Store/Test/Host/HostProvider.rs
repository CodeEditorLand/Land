//! # LibraryStore::Test::HostProvider: host contract and provider validation, port coverage and resolution
//!
//! ## Contract
//!
//! - `Host::Contract::Defaults()` and `Host::Provider::Defaults()` MUST
//!   validate, and `Host::Provider::Missing_Ports(<Contract>, <Provider>)` MUST
//!   report no unbound port for the Tauri provider.
//! - `Host::Contract::Validate` MUST refuse a stale digest or empty
//!   `Operations`; `Host::Provider::Validate` MUST refuse duplicate or
//!   malformed bindings, unknown state, unknown contract or stale digest
//!   (mechanism: `Result`).
//! - `Host::Provider::Resolve(<Contract>, <Port>, <Providers>)` MUST return the
//!   bound expression for a bound port, ignore retired providers, and refuse a
//!   missing port, no active provider or two active providers (mechanism:
//!   `Result`).
//! - `Host::Contract::Write`/`Read` and `Host::Provider::Write`/`Read` MUST
//!   round-trip the defaults.
//!
//! ## Limits
//!
//! - Only the Tauri provider and one contract are exercised; the resolved
//!   expression is inspected for `__LAND_HOST__`, not executed.
//! - Error text is checked only for the named port, provider or ambiguity
//!   phrase.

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

fn Provider() -> Host::Provider::Type {
	Host::Provider::Defaults()
		.into_iter()
		.next()
		.expect("the Tauri provider is declared")
}

#[test]
fn The_Default_Contract_And_Provider_Validate() {
	let Contract = Host::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	assert!(Host::Contract::Validate(Path::new(""), &Contract).is_ok());

	let Each = Provider();

	assert!(Host::Provider::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn The_Tauri_Provider_Covers_Every_Contract_Port() {
	let Contract = Host::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	let Each = Provider();

	let Missing =
		Host::Provider::Missing_Ports(&Contract, &Each).expect("binds");

	assert!(
		Missing.is_empty(),
		"the Tauri provider leaves no port unbound: {Missing:?}"
	);
}

#[test]
fn A_Tampered_Contract_Digest_Is_Refused() {
	let mut Contract = Host::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Digest = String::from("0000");

	assert!(Host::Contract::Validate(Path::new(""), &Contract).is_err());

	let mut Contract = Host::Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Operations.clear();

	assert!(Host::Contract::Validate(Path::new(""), &Contract).is_err());
}

#[test]
fn A_Provider_Refuses_Bad_Bindings_State_And_Digest() {
	let mut Each = Provider();

	Each.Bindings.push(String::from("Invoke=again"));

	assert!(Host::Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Bindings = vec![String::from("no-equals")];

	assert!(Host::Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.State = String::from("Gone");

	assert!(Host::Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Digest = String::from("0000");

	assert!(Host::Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Contract = String::from("Host/Unknown");

	Each.Digest = Host::Provider::Digest_For(&Each);

	assert!(Host::Provider::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Resolve_Binds_The_Port_And_Refuses_Ambiguity() {
	let Providers = vec![Provider()];

	let Expr = Host::Provider::Resolve("Host/Contract", "Invoke", &Providers)
		.expect("Invoke resolves");

	assert!(
		Expr.contains("__LAND_HOST__"),
		"the bridge host binding is returned: {Expr}"
	);

	let Error =
		Host::Provider::Resolve("Host/Contract", "Teleport", &Providers)
			.expect_err("an unbound port refuses");

	assert!(Error.contains("Teleport"), "the refusal names the port: {Error}");

	let mut Retired = Provider();

	Retired.ID = String::from("Tauri-Old");

	Retired.State = String::from("Retired");

	Retired.Digest = Host::Provider::Digest_For(&Retired);

	let Error = Host::Provider::Resolve(
		"Host/Contract",
		"Invoke",
		&[Retired.clone(), Provider()],
	)
	.expect("the retired row does not compete");

	assert!(Error.contains("__LAND_HOST__"));

	let Error = Host::Provider::Resolve("Host/Contract", "Invoke", &[Retired])
		.expect_err("a retired-only contract has no active provider");

	assert!(
		Error.contains("no active"),
		"the refusal names the missing provider: {Error}"
	);

	let Error = Host::Provider::Resolve(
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

	Host::Contract::Write(&At, &Host::Contract::Defaults())
		.expect("writes contracts");

	Host::Provider::Write(&At, &Host::Provider::Defaults())
		.expect("writes providers");

	assert_eq!(Host::Contract::Read(&At).expect("reads contracts").len(), 1);

	let Back = Host::Provider::Read(&At).expect("reads providers");

	assert_eq!(Back.len(), 1);

	assert_eq!(Back[0].ID, "Tauri");

	let _ = std::fs::remove_file(&At);
}
