//! # Identity::Configuration::Read: read the configuration the caller states
//!
//! ## Contract
//!
//! - `Fn(Schema, Profile, &Inventory::IdentityInventory, Lookup) ->
//!   Error::Result::ErrorResultType<(Struct, Coverage::IdentityCoverageEnum)>`:
//!   read the inventory's declared variables through `Lookup`, fold in target
//!   features and the compiler's `-vV` identity, and return the value with its
//!   digest and coverage.
//! - `MUST` ask `Lookup` only for names declared in `Inventory.Environment`
//!   (mechanism: `Declared` is the only call site).
//! - `MUST` name the five unobserved inputs in `Unresolved` and derive coverage
//!   from that list (mechanism: `Unresolved` constant; `match
//!   Value.Unresolved.is_empty()`).
//! - `MUST` refuse a missing or undeclared required variable (mechanism:
//!   `Result` with `Error::IdentityErrorEnum::Refused`).
//! - `MUST` run `RUSTC` (default `rustc`) with `-vV` and refuse a spawn failure
//!   or a missing release line (mechanism: `Result` with
//!   `Error::IdentityErrorEnum::Command`).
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

mod Compiler;

mod Declared;

mod Features;

mod Optional;

mod Unresolved;

mod Variable;

/// Read one compilation's configuration, as a value and its coverage.
///
/// # Errors
///
/// Returns `Err` when a required variable is unstated, a name is not declared
/// by the inventory, or the compiler command fails.
pub fn Fn<Lookup: Fn(&str) -> Option<String>>(
	Schema: Schema::IdentitySchema,

	Profile: Profile::IdentityProfile,

	Inventory: &Inventory::IdentityInventory,

	Lookup: Lookup,
) -> super::super::Error::Result::ErrorResultType<(
	IdentityConfigurationRow,
	Coverage::IdentityCoverageEnum,
)> {
	let Stated = Declared::Fn(Inventory, &Lookup);

	let Value = IdentityConfigurationRow {
		Debug: Variable::Fn(&Stated, "DEBUG")?,

		Features: Features::Fn(&Variable::Fn(
			&Stated,
			"CARGO_CFG_TARGET_FEATURE",
		)?),

		Host: Variable::Fn(&Stated, "HOST")?,

		OptLevel: Variable::Fn(&Stated, "OPT_LEVEL")?,

		Panic: Variable::Fn(&Stated, "CARGO_CFG_PANIC")?,

		Profile: Variable::Fn(&Stated, "PROFILE")?,

		Rustc: Compiler::Fn(
			&Optional::Fn(&Stated, "RUSTC")
				.unwrap_or_else(|| "rustc".to_string()),
		)?,

		Rustflags: M!(Optional::Fn(&Stated, "CARGO_ENCODED_RUSTFLAGS")
			.or_else(|| Optional::Fn(&Stated, "RUSTFLAGS"))
			|> Default),

		Target: Variable::Fn(&Stated, "TARGET")?,

		Unresolved: Unresolved::Const
			.iter()
			.map(|Each| Each.to_string())
			.collect(),
	};

	let Coverage = match Value.Unresolved.is_empty() {
		true => {
			Coverage::IdentityCoverageEnum::Complete(super::Digest::Fn(
				Schema, Profile, &Value,
			))
		},

		false => {
			Coverage::IdentityCoverageEnum::Partial(super::Digest::Fn(
				Schema, Profile, &Value,
			))
		},
	};

	Ok((Value, Coverage))
}

use super::{
	super::{Coverage, Domain, Inventory, Profile, Schema},
	IdentityConfigurationRow,
};
