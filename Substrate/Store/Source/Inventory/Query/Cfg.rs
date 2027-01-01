//! # Query::Cfg: the build script's cfg flags, derived
//!
//! ## Contract
//!
//! - One tracked function MUST derive the `cargo:rustc-cfg`/`rustc-check-cfg`
//!   lines from the capture's rails and subscriptions by calling
//!   `Emit::Cfg_Flags_From`.
//! - A second derivation MUST be refused; a stored answer MUST be refused.
//!
//! ## Limits
//!
//! - `Emit::Cfg_Flags_From` stays the one implementation of the rule.
//! - Nothing is cached to disk; a fresh database recomputes and must agree.

/// The cfg lines for one capture.
#[salsa::tracked]
pub fn Fn(
	Database: &dyn super::Database::Trait::QueryDatabase,

	Input: super::Table::QueryTable,
) -> String {
	crate::Build::Emit::Cfg_Flags_From::Fn(
		&Input.Rails(Database),
		&Input.Subscriptions(Database),
	)
}
