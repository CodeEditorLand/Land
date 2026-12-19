//! # Store::Test::HostOverride: override and substitution validation, resolution and rollback swap
//!
//! ## Contract
//!
//! - `HostOverride::Validate` and `HostSubstitution::Validate` MUST accept
//!   complete rows and MUST refuse bad precedence, unknown port/host/provider,
//!   identical `From`/`To`, unknown state, or stale digest (mechanism:
//!   `Result`).
//! - `HostOverride::Resolve(<Contract>, <Port>, <Overrides>, <Providers>)` MUST
//!   pick the highest-precedence override, MUST fall back to the provider when
//!   none applies, and MUST refuse ties or a retired provider (mechanism:
//!   `Result`).
//! - `HostSubstitution::Swap(<Row>)` MUST reverse `From`/`To` into a `Rollback`
//!   row with a matching digest.
//! - `HostSubstitution::Current(<Contract>, <Rows>)` MUST return the single
//!   `Active` swap and MUST refuse two active swaps (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Uses one `Host/Contract` fixture and the Tauri provider; guard expressions
//!   are recorded but not evaluated here.
//! - Only two override precedence levels and one rollback swap are exercised.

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

use Store::{HostOverride, HostProvider, HostSubstitution};

mod Support;

use Support::Scratch;

fn Provider() -> HostProvider::Type {
	HostProvider::Defaults()
		.into_iter()
		.next()
		.expect("the Tauri provider is declared")
}

fn Override_Row(
	Id:&str,

	Port:&str,

	Precedence:u32,

	Guard:&str,
) -> HostOverride::Type {
	let mut Each = HostOverride::Type {
		Contract:String::from("Host/Contract"),

		Derivation:String::from("test"),

		Digest:String::new(),

		Guard:String::from(Guard),

		Host:String::from("Tauri"),

		Id:String::from(Id),

		Port:String::from(Port),

		Precedence,

		Provider:String::from("Tauri"),
	};

	Each.Digest = HostOverride::Digest_For(&Each);

	Each
}

fn Sub_Row(Id:&str, From:&str, To:&str, State:&str) -> HostSubstitution::Type {
	let mut Each = HostSubstitution::Type {
		Contract:String::from("Host/Contract"),

		Digest:String::new(),

		From:String::from(From),

		Id:String::from(Id),

		State:String::from(State),

		To:String::from(To),

		Verification:String::from("cargo test -p Store --test HostOverride"),
	};

	Each.Digest = HostSubstitution::Digest_For(&Each);

	Each
}

#[test]
fn A_Complete_Override_And_Substitution_Validate() {
	let Each = Override_Row("Tauri/Clipboard/macOS", "Clipboard", 10, "");

	assert!(HostOverride::Validate(Path::new(""), &Each).is_ok());

	let Each = Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active");

	assert!(HostSubstitution::Validate(Path::new(""), &Each).is_ok());
}

#[test]
fn Override_Refuses_Bad_Precedence_Port_Host_And_Digest() {
	let mut Each = Override_Row("O", "Clipboard", 0, "");

	assert!(HostOverride::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Teleport", 1, "");

	assert!(HostOverride::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Host = String::from("Nowhere");

	Each.Digest = HostOverride::Digest_For(&Each);

	assert!(HostOverride::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Provider = String::from("Nowhere");

	Each.Digest = HostOverride::Digest_For(&Each);

	assert!(HostOverride::Validate(Path::new(""), &Each).is_err());

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Digest = String::from("0000");

	assert!(HostOverride::Validate(Path::new(""), &Each).is_err());
}

#[test]
fn Resolve_Prefers_The_Highest_Precedence_Override() {
	let Providers = vec![Provider()];

	let Low = Override_Row("O/Low", "Clipboard", 1, "");

	let High = Override_Row("O/High", "Clipboard", 10, "Profile=Desktop");

	let (Provider_Id, Expr) = HostOverride::Resolve(
		"Host/Contract",
		"Clipboard",
		&[Low.clone(), High.clone()],
		&Providers,
	)
	.expect("resolves");

	assert_eq!(Provider_Id, "Tauri");

	assert!(Expr.contains("__TAURI__"));

	let Error = HostOverride::Resolve(
		"Host/Contract",
		"Clipboard",
		&[Low.clone(), High, High_Clone(&Low)],
		&Providers,
	)
	.expect_err("two at the top precedence refuse");

	assert!(
		Error.contains("overrides at precedence"),
		"the refusal names the ambiguity: {Error}"
	);

	let (Provider_Id, Expr) =
		HostOverride::Resolve("Host/Contract", "Invoke", &[], &Providers)
			.expect("no override falls back to the provider");

	assert_eq!(Provider_Id, "Tauri");

	assert!(Expr.contains("__TAURI__"));
}

fn High_Clone(Low:&HostOverride::Type) -> HostOverride::Type {
	let mut Copy = Low.clone();

	Copy.Id = String::from("O/High-2");

	Copy.Precedence = 10;

	Copy.Digest = HostOverride::Digest_For(&Copy);

	Copy
}

#[test]
fn An_Override_Naming_A_Retired_Provider_Refuses() {
	let mut Retired = Provider();

	Retired.Id = String::from("Tauri-Old");

	Retired.State = String::from("Retired");

	Retired.Digest = HostProvider::Digest_For(&Retired);

	let mut Each = Override_Row("O", "Clipboard", 1, "");

	Each.Provider = String::from("Tauri-Old");

	Each.Digest = HostOverride::Digest_For(&Each);

	let Error = HostOverride::Resolve(
		"Host/Contract",
		"Clipboard",
		&[Each],
		&[Retired],
	)
	.expect_err("a retired provider refuses");

	assert!(Error.contains("Retired"), "the refusal names the state: {Error}");
}

#[test]
fn Substitution_Is_Reversible_And_Current_Is_Unique() {
	let Each = Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active");

	assert_eq!(
		HostSubstitution::Current("Host/Contract", &[Each.clone()])
			.expect("current")
			.map(|One| One.Id.clone())
			.as_deref(),
		Some("Tauri-to-GPUI")
	);

	let Reverse = HostSubstitution::Swap(&Each);

	assert_eq!(Reverse.State, "Rollback");

	assert_eq!(Reverse.From, "GPUI");

	assert_eq!(Reverse.To, "Tauri");

	assert_eq!(Reverse.Digest, HostSubstitution::Digest_For(&Reverse));

	assert!(
		HostSubstitution::Validate(Path::new(""), &Reverse).is_ok(),
		"the rollback row validates"
	);

	assert!(
		HostSubstitution::Current("Host/Contract", &[Reverse])
			.expect("current")
			.is_none(),
		"a rollback row is not the active swap"
	);

	let Second = Sub_Row("Tauri-to-Node", "Tauri", "Node", "Active");

	let Error =
		HostSubstitution::Current("Host/Contract", &[Each.clone(), Second])
			.expect_err("two active swaps refuse");

	assert!(
		Error.contains("active substitutions"),
		"the refusal names the ambiguity: {Error}"
	);

	let mut Bad = Each.clone();

	Bad.To = Bad.From.clone();

	Bad.Digest = HostSubstitution::Digest_For(&Bad);

	assert!(HostSubstitution::Validate(Path::new(""), &Bad).is_err());

	let mut Bad = Each.clone();

	Bad.State = String::from("Gone");

	Bad.Digest = HostSubstitution::Digest_For(&Bad);

	assert!(HostSubstitution::Validate(Path::new(""), &Bad).is_err());

	let mut Bad = Each.clone();

	Bad.Digest = String::from("0000");

	assert!(HostSubstitution::Validate(Path::new(""), &Bad).is_err());
}

#[test]
fn Override_And_Substitution_Round_Trip() {
	let At = Scratch("host-override");

	HostProvider::Write(&At, &HostProvider::Defaults())
		.expect("writes providers");

	HostOverride::Write(&At, &[Override_Row("O", "Clipboard", 1, "")])
		.expect("writes overrides");

	HostSubstitution::Write(
		&At,
		&[Sub_Row("Tauri-to-GPUI", "Tauri", "GPUI", "Active")],
	)
	.expect("writes substitutions");

	assert_eq!(HostOverride::Read(&At).expect("reads overrides").len(), 1);

	assert_eq!(
		HostSubstitution::Read(&At).expect("reads substitutions").len(),
		1
	);

	let _ = std::fs::remove_file(&At);
}
