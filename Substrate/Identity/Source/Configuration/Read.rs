//! # Identity::Configuration::Read: read the configuration the caller states
//!
//! ## Contract
//!
//! - `Fn(Schema, Profile, &Inventory::Struct, Lookup) ->
//!   Error::Result::Type<(Struct, Coverage::Enum)>`: read the inventory's
//!   declared variables through `Lookup`, fold in target features and the
//!   compiler's `-vV` identity, and return the value with its digest and
//!   coverage.
//! - `MUST` ask `Lookup` only for names declared in `Inventory.Environment`
//!   (mechanism: `Declared` is the only call site).
//! - `MUST` name the five unobserved inputs in `Unresolved` and derive coverage
//!   from that list (mechanism: `Unresolved` constant; `match
//!   Value.Unresolved.is_empty()`).
//! - `MUST` refuse a missing or undeclared required variable (mechanism:
//!   `Result` with `Error::Enum::Refused`).
//! - `MUST` run `RUSTC` (default `rustc`) with `-vV` and refuse a spawn failure
//!   or a missing release line (mechanism: `Result` with
//!   `Error::Enum::Command`).
//! - Refuses the environment at large: only named variables are asked for
//!   (mechanism: `Lookup` calls in `Declared`).
//!
//! ## Limits
//!
//! - Does not observe `linker`, `lto`, `codegen-units`, the native toolchain or
//!   generated sources; it names them in `Unresolved`.
//! - Does not default a missing required variable; optional rustflags and
//!   `RUSTC` fall back to empty and `rustc`.
//! - Does not require a commit hash in `rustc -vV`; an empty commit leaves the
//!   release string.
//!
//! Because: Cargo knows the configuration and the build script does not, so
//! the reader states what Cargo says and names what it cannot see.
//!
//! Implementation detail: `Unresolved`, `Declared`, `Variable`, `Optional`,
//! `Features` and `Compiler` are used by `Fn` alone.

use super::{
	super::{Coverage, Domain, Inventory, Profile, Schema},
	Struct,
};

/// The inputs this reader cannot observe, named rather than omitted.
const Unresolved:[&str; 5] =
	["linker", "lto", "codegen-units", "native-toolchain", "generated-sources"];

/// Read one compilation's configuration, as a value and its coverage.
///
/// # Errors
///
/// Returns `Err` when a required variable is unstated, a name is not declared
/// by the inventory, or the compiler command fails.
pub fn Fn<Lookup:Fn(&str) -> Option<String>>(
	Schema:Schema::Type,

	Profile:Profile::Enum,

	Inventory:&Inventory::Struct,

	Lookup:Lookup,
) -> super::super::Error::Result::Type<(Struct, Coverage::Enum)> {

	let Stated = Declared(Inventory, &Lookup);

	let Value = Struct {
		Debug:Variable(&Stated, "DEBUG")?,

		Features:Features(&Variable(&Stated, "CARGO_CFG_TARGET_FEATURE")?),

		Host:Variable(&Stated, "HOST")?,

		OptLevel:Variable(&Stated, "OPT_LEVEL")?,

		Panic:Variable(&Stated, "CARGO_CFG_PANIC")?,

		Profile:Variable(&Stated, "PROFILE")?,

		Rustc:Compiler(
			&Optional(&Stated, "RUSTC").unwrap_or_else(|| "rustc".to_string()),
		)?,

		Rustflags:M!(Optional(&Stated, "CARGO_ENCODED_RUSTFLAGS")
			.or_else(|| Optional(&Stated, "RUSTFLAGS"))
			|> Default),

		Target:Variable(&Stated, "TARGET")?,

		Unresolved:Unresolved.iter().map(|Each| Each.to_string()).collect(),
	};

	let Coverage = match Value.Unresolved.is_empty() {
		true => {
			Coverage::Enum::Complete(super::Digest::Fn(Schema, Profile, &Value))
		},

		false => {
			Coverage::Enum::Partial(super::Digest::Fn(Schema, Profile, &Value))
		},
	};

	Ok((Value, Coverage))
}

/// Every declared name, asked once, in inventory order.
///
/// This is the only call site of the lookup: a name the inventory does not list
/// is never asked for, and a field read below can only answer from this list.
fn Declared<Lookup:Fn(&str) -> Option<String>>(
	Inventory:&Inventory::Struct,

	Lookup:&Lookup,
) -> Vec<(String, Option<String>)> {

	Inventory
		.Environment
		.iter()
		.map(|Each| (Each.Name.clone(), Lookup(&Each.Name)))
		.collect()
}

/// One variable the caller states, or the refusal that says it did not.
fn Variable(
	Stated:&[(String, Option<String>)],

	Name:&str,
) -> super::super::Error::Result::Type<String> {

	match Stated.iter().find(|Each| Each.0 == Name) {
		Some((_, Some(Each))) => Ok(Each.clone()),

		Some((_, None)) => {
			Err(super::super::Error::Enum::Refused(format!(
				"{Name} is not stated by the caller"
			)))
		},

		None => {
			Err(super::super::Error::Enum::Refused(format!(
				"the inventory does not declare {Name}, so the configuration \
				 cannot be named"
			)))
		},
	}
}

/// One optional variable, or none when the inventory omits or does not state
/// it.
fn Optional(Stated:&[(String, Option<String>)], Name:&str) -> Option<String> {

	Stated.iter().find(|Each| Each.0 == Name).and_then(|Each| Each.1.clone())
}

/// The enabled target features, sorted and deduplicated.
fn Features(Value:&str) -> Vec<String> {

	let mut Out:Vec<String> = Value
		.split(',')
		.filter(|Each| !Each.is_empty())
		.map(|Each| Each.to_string())
		.collect();

	Out.sort();

	Out.dedup();

	Out
}

/// The compiler's release and commit, as `rustc -vV` reports them.
fn Compiler(Program:&str) -> super::super::Error::Result::Type<String> {

	let Output = std::process::Command::new(Program)
		.arg("-vV")
		.output()
		.map_err(|Each| {
			super::super::Error::Enum::Command(format!("{Program} -vV: {Each}"))
		})?;

	let Text = String::from_utf8_lossy(&Output.stdout);

	let mut Release = String::new();

	let mut Commit = String::new();

	for Line in Text.lines() {
		match Line.strip_prefix("release: ") {
			Some(Each) => Release = Each.trim().to_string(),

			None => {},
		}

		match Line.strip_prefix("commit-hash: ") {
			Some(Each) => Commit = Each.trim().to_string(),

			None => {},
		}
	}

	match Release.is_empty() {
		true => {
			Err(super::super::Error::Enum::Command(format!(
				"{Program} -vV named no release"
			)))
		},

		false => Ok(format!("{Release} {Commit}").trim().to_string()),
	}
}
