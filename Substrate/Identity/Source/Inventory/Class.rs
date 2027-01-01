//! # Identity::Inventory::Class: who sets a variable the capture reads
//!
//! ## Contract
//!
//! - `InventoryClass`: the two classes of environment name: `Cargo` sets the
//!   value per build, `External` arrives from outside Cargo.
//! - `MUST` classify every declared name as one of the two (mechanism: closed
//!   enum carried by `Environment::InventoryEnvironment`).
//! - Refuses a third class and an unclassified name (mechanism: enum with no
//!   default).
//!
//! ## Limits
//!
//! - Does not decide which names are watched; `Directive::Fn` emits
//!   `rerun-if-env-changed` only for `External`.
//! - Does not list the environment names; `Inventory::Fn` declares them.
//!
//! Because: Cargo sets `TARGET`, `HOST`, `PROFILE`, `OPT_LEVEL`, `DEBUG` and
//! `CARGO_CFG_*` itself, so a `rerun-if-env-changed` directive for them
//! claims a dependency Cargo already guarantees.

/// Who sets an environment name the capture reads.
#[derive(
	Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize,
)]
pub enum InventoryClass {
	/// Cargo sets this value for every build script, per build.
	Cargo,

	/// The value arrives from outside Cargo, so a change must rerun the script.
	External,
}
