//! # Query::Cfg: the build script's cfg flags, derived
//!
//! ## What this is
//!
//! One tracked function: the `cargo:rustc-cfg` / `rustc-check-cfg` lines a
//! build script prints, derived from the rails and subscriptions of a capture.
//!
//! ## Why it exists
//!
//! `Mountain`'s `EmitCfgFlags` read the two tables and called
//! `Emit::Cfg_Flags_From` itself. The flags are a function of the rows, so the
//! question belongs in the graph: a second call over the same capture prints
//! nothing new and re-derives nothing.
//!
//! ## What it refuses
//!
//! - A second derivation: the body calls `Emit::Cfg_Flags_From`, which stays
//!   the one implementation of the rule.
//! - A stored answer: nothing is cached to disk; a fresh database recomputes
//!   and must agree.

/// The cfg lines for one capture.
#[salsa::tracked]
pub fn Fn(
	Database:&dyn super::Database::DB,

	Input:super::Tables::Struct,
) -> String {

	crate::Emit::Cfg_Flags_From(
		&Input.Rails(Database),

		&Input.Subscriptions(Database),
	)
}
