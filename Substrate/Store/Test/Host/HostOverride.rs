//! # LibraryStore::Test::HostOverride: override and substitution validation, resolution and rollback swap
//!
//! ## Contract
//!
//! - `Host::Dispersion::Override::Validate` and
//!   `Host::Dispersion::Substitution::Validate` MUST accept complete rows and
//!   MUST refuse bad precedence, unknown port/host/provider, identical
//!   `From`/`To`, unknown state, or stale digest (mechanism: `Result`).
//! - `Host::Dispersion::Override::Resolve(<Contract>, <Port>, <Overrides>,
//!   <Providers>)` MUST pick the highest-precedence override, MUST fall back to
//!   the provider when none applies, and MUST refuse ties or a retired provider
//!   (mechanism: `Result`).
//! - `Host::Dispersion::Substitution::Swap(<Row>)` MUST reverse `From`/`To`
//!   into a `Rollback` row with a matching digest.
//! - `Host::Dispersion::Substitution::Current(<Contract>, <Rows>)` MUST return
//!   the single `Active` swap and MUST refuse two active swaps (mechanism:
//!   `Result`).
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

#[path = "../Support.rs"]
mod Support;

#[path = "HostOverride/A_Complete_Override_And_Substitution_Validate.rs"]
pub mod A_Complete_Override_And_Substitution_Validate;

#[path = "HostOverride/Override_Refuses_Bad_Precedence_Port_Host_And_Digest.rs"]
pub mod Override_Refuses_Bad_Precedence_Port_Host_And_Digest;

#[path = "HostOverride/Resolve_Prefers_The_Highest_Precedence_Override.rs"]
pub mod Resolve_Prefers_The_Highest_Precedence_Override;

#[path = "HostOverride/An_Override_Naming_A_Retired_Provider_Refuses.rs"]
pub mod An_Override_Naming_A_Retired_Provider_Refuses;

#[path = "HostOverride/Substitution_Is_Reversible_And_Current_Is_Unique.rs"]
pub mod Substitution_Is_Reversible_And_Current_Is_Unique;

#[path = "HostOverride/Override_And_Substitution_Round_Trip.rs"]
pub mod Override_And_Substitution_Round_Trip;
