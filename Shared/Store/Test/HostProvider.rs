//! Host contract and provider validation, port coverage, resolution and the
//! store round-trip.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use std::path::Path;

use Store::{Host_Contract, Host_Provider};

fn Provider() -> Host_Provider::Type {
	Host_Provider::Defaults()
		.into_iter()
		.next()
		.expect("the Tauri provider is declared")
}

#[test]
fn The_Default_Contract_And_Provider_Validate() {
	let Contract = Host_Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	assert!(Host_Contract::Validate(Path::new(""), &Contract).is_ok());

	let Each = Provider();

	assert!(Host_Provider::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn The_Tauri_Provider_Covers_Every_Contract_Port() {
	let Contract = Host_Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	let Each = Provider();

	let Missing =
		Host_Provider::Missing_Ports(&Contract, &Each).expect("binds");

	assert!(
		Missing.is_empty(),
		"the Tauri provider leaves no port unbound: {Missing:?}"
	);
}

#[test]
fn A_Tampered_Contract_Digest_Is_Refused() {
	let mut Contract = Host_Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Digest = String::from("0000");

	assert!(Host_Contract::Validate(Path::new(""), &Contract).is_err());

	let mut Contract = Host_Contract::Defaults()
		.into_iter()
		.next()
		.expect("the host contract is declared");

	Contract.Operations.clear();

	assert!(Host_Contract::Validate(Path::new(""), &Contract).is_err());
}

#[test]
fn A_Provider_Refuses_Bad_Bindings_State_And_Digest() {
	let mut Each = Provider();

	Each.Bindings.push(String::from("Invoke=again"));

	assert!(Host_Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Bindings = vec![String::from("no-equals")];

	assert!(Host_Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.State = String::from("Gone");

	assert!(Host_Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Digest = String::from("0000");

	assert!(Host_Provider::Validate(Path::new(""), &Each).is_err());

	let mut Each = Provider();

	Each.Contract = String::from("Host/Unknown");

	Each.Digest = Host_Provider::Digest_For(&Each);

	assert!(Host_Provider::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Resolve_Binds_The_Port_And_Refuses_Ambiguity() {
	let Providers = vec![Provider()];

	let Expr = Host_Provider::Resolve("Host/Contract", "Invoke", &Providers)
		.expect("Invoke resolves");

	assert!(
		Expr.contains("__TAURI__"),
		"the Tauri binding is returned: {Expr}"
	);

	let Error = Host_Provider::Resolve("Host/Contract", "Teleport", &Providers)
		.expect_err("an unbound port refuses");

	assert!(Error.contains("Teleport"), "the refusal names the port: {Error}");

	let mut Retired = Provider();

	Retired.Id = String::from("Tauri-Old");

	Retired.State = String::from("Retired");

	Retired.Digest = Host_Provider::Digest_For(&Retired);

	let Error = Host_Provider::Resolve(
		"Host/Contract",
		"Invoke",
		&[Retired.clone(), Provider()],
	)
	.expect("the retired row does not compete");

	assert!(Error.contains("__TAURI__"));

	let Error = Host_Provider::Resolve("Host/Contract", "Invoke", &[Retired])
		.expect_err("a retired-only contract has no active provider");

	assert!(
		Error.contains("no active"),
		"the refusal names the missing provider: {Error}"
	);

	let Error = Host_Provider::Resolve(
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
	let At = std::env::temp_dir()
		.join(format!("store-host-provider-{}.redb", std::process::id()));

	let _ = std::fs::remove_file(&At);

	Host_Contract::Write(&At, &Host_Contract::Defaults())
		.expect("writes contracts");

	Host_Provider::Write(&At, &Host_Provider::Defaults())
		.expect("writes providers");

	assert_eq!(Host_Contract::Read(&At).expect("reads contracts").len(), 1);

	let Back = Host_Provider::Read(&At).expect("reads providers");

	assert_eq!(Back.len(), 1);

	assert_eq!(Back[0].Id, "Tauri");

	let _ = std::fs::remove_file(&At);
}
