//! # LibraryStore::Test::HostProvider: host contract and provider validation, port coverage and resolution
//!
//! ## Contract
//!
//! - `Host::Declaration::Contract::Defaults()` and
//!   `Host::Dispersion::Provider::Defaults()` MUST validate, and
//!   `Host::Dispersion::Provider::Missing_Ports(<Contract>, <Provider>)` MUST
//!   report no unbound port for the Tauri provider.
//! - `Host::Declaration::Contract::Validate` MUST refuse a stale digest or
//!   empty `Operations`; `Host::Dispersion::Provider::Validate` MUST refuse
//!   duplicate or malformed bindings, unknown state, unknown contract or stale
//!   digest (mechanism: `Result`).
//! - `Host::Dispersion::Provider::Resolve(<Contract>, <Port>, <Providers>)`
//!   MUST return the bound expression for a bound port, ignore retired
//!   providers, and refuse a missing port, no active provider or two active
//!   providers (mechanism: `Result`).
//! - `Host::Declaration::Contract::Write`/`Read` and
//!   `Host::Dispersion::Provider::Write`/`Read` MUST round-trip the defaults.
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

#[path = "../Support.rs"]
mod Support;

#[path = "HostProvider/The_Default_Contract_And_Provider_Validate.rs"]
pub mod The_Default_Contract_And_Provider_Validate;

#[path = "HostProvider/The_Tauri_Provider_Covers_Every_Contract_Port.rs"]
pub mod The_Tauri_Provider_Covers_Every_Contract_Port;

#[path = "HostProvider/A_Tampered_Contract_Digest_Is_Refused.rs"]
pub mod A_Tampered_Contract_Digest_Is_Refused;

#[path = "HostProvider/A_Provider_Refuses_Bad_Bindings_State_And_Digest.rs"]
pub mod A_Provider_Refuses_Bad_Bindings_State_And_Digest;

#[path = "HostProvider/Resolve_Binds_The_Port_And_Refuses_Ambiguity.rs"]
pub mod Resolve_Binds_The_Port_And_Refuses_Ambiguity;

#[path = "HostProvider/Contract_And_Provider_Round_Trip.rs"]
pub mod Contract_And_Provider_Round_Trip;
