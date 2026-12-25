//! # LibraryStore::Test::Surface: Surface and Mechanism row validation and the store census
//!
//! ## Contract
//!
//! - `Surface::Validate` MUST accept a complete surface whose `ID` equals
//!   `Surface::ID_Of(<Plane>, <Mechanism>, <Key>, <Method>)` and MUST refuse a
//!   non-canonical id, a missing field, an unknown plane or mechanism, an
//!   unknown provider or an unknown status (mechanism: `Result`).
//! - A `Derived` or `Hole` surface MAY carry provider `Unknown`, while a
//!   `Declared` surface MUST name a provider.
//! - `Mechanism::Defaults()` MUST declare valid mechanisms whose plane is in
//!   `Mechanism::Planes` and whose collector is non-empty.
//! - `Surface::Write`/`Read` MUST round-trip rows, and `Surface::Census(<At>)`
//!   MUST count total/derived/hole surfaces per mechanism.
//!
//! ## Limits
//!
//! - Only the `RendererMain` fixture, the mechanism defaults and two written
//!   surfaces are exercised.
//! - Census assertions cover two mechanisms, not the full mechanism universe.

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

mod Support;

#[path = "Surface/A_Complete_Surface_Is_Accepted.rs"]
pub mod A_Complete_Surface_Is_Accepted;

#[path = "Surface/The_ID_Must_Be_Canonical.rs"]
pub mod The_ID_Must_Be_Canonical;

#[path = "Surface/Missing_Fields_Are_Refused.rs"]
pub mod Missing_Fields_Are_Refused;

#[path = "Surface/Unknown_Plane_And_Mechanism_Are_Refused.rs"]
pub mod Unknown_Plane_And_Mechanism_Are_Refused;

#[path = "Surface/Provider_And_Status_Are_Checked.rs"]
pub mod Provider_And_Status_Are_Checked;

#[path = "Surface/The_Mechanism_Defaults_Name_Their_Plane_And_Collector.rs"]
pub mod The_Mechanism_Defaults_Name_Their_Plane_And_Collector;

#[path = "Surface/Surfaces_Write_Read_And_Census_By_Mechanism.rs"]
pub mod Surfaces_Write_Read_And_Census_By_Mechanism;
