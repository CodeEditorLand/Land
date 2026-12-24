//! # LibraryStore::Test::HostTemplate: template validation, binding lookup, overload derivation and substitution
//!
//! ## Contract
//!
//! - `Host::Declaration::Template::Defaults()` MUST declare the active Tauri
//!   template and a Mock overload sharing the same ports, and both MUST
//!   validate.
//! - `Host::Declaration::Template::Binding_For(<Template>, <Port>)` MUST return
//!   the bound expression for a declared port and `None` otherwise.
//! - `Host::Declaration::Template::Overload(<Template>, <Host>, <Bindings>,
//!   <Owner>)` MUST derive an `Overload` template with the same ports and a
//!   valid digest.
//! - `Host::Declaration::Template::Substitute(<From>, <To>)` MUST derive an
//!   active substitution when `<To>` binds every port and MUST refuse a partial
//!   target (mechanism: `Result`).
//! - `Host::Declaration::Template::Provider_For(<Template>, <Contract>,
//!   <Requires>, <Tokens>, <Owner>)` MUST equal the Tauri `HostProvider` row.
//! - Refuses unknown state, malformed binding or stale digest (mechanism:
//!   `Result` from `Host::Declaration::Template::Validate`).
//!
//! ## Limits
//!
//! - Only the two default templates are exercised; extra overloads and non-IPC
//!   contracts are not covered.
//! - The provider equality check assumes the Tauri provider remains the first
//!   default row.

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

#[path = "HostTemplate/The_Default_Templates_Validate.rs"]
pub mod The_Default_Templates_Validate;

#[path = "HostTemplate/Binding_For_Resolves_One_Port.rs"]
pub mod Binding_For_Resolves_One_Port;

#[path = "HostTemplate/Overload_Derives_Another_Host_From_The_Same_Ports.rs"]
pub mod Overload_Derives_Another_Host_From_The_Same_Ports;

#[path = "HostTemplate/Bad_State_Binding_And_Digest_Are_Refused.rs"]
pub mod Bad_State_Binding_And_Digest_Are_Refused;

#[path = "HostTemplate/Substitute_Admits_A_Complete_Target_And_Refuses_A_Partial_One.rs"]
pub mod Substitute_Admits_A_Complete_Target_And_Refuses_A_Partial_One;

#[path = "HostTemplate/A_Template_Derives_The_HostProvider_Row.rs"]
pub mod A_Template_Derives_The_HostProvider_Row;

#[path = "HostTemplate/Templates_Round_Trip_Through_The_Store.rs"]
pub mod Templates_Round_Trip_Through_The_Store;
