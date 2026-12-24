//! # LibraryStore::Test::Join: the N2 joins over synthetic typed rows
//!
//! ## Contract
//!
//! - `Join::Proxy_Methods(<Proxies>, <Schemas>)` MUST emit one surface per
//!   matching interface method and skip non-method members.
//! - `Join::Command_Routes(<Routes>, <Commands>)` MUST join a route to its
//!   command source and MUST emit no row for a route without a command.
//! - `Join::S2_From_Surfaces(<Surfaces>)` MUST group invocations into one
//!   sequence per plane and derive one flow per sequence.
//! - `Join::Shapes_From_Schemas(<Schemas>)` MUST map an interface with members
//!   to a `Shape` (arity 1) and an enum to an `Atom` (arity 0).
//! - `Join::Service_Boundaries(<Boundaries>, <Services>)` MUST emit a row only
//!   when the named service exists.
//!
//! ## Limits
//!
//! - All rows are synthetic fixtures; no store is opened, and only the listed
//!   join pairs are covered.
//! - The tests assert the specific derived ids and fields, not join ordering
//!   across multiple inputs.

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

#[path = "Join/Proxy_Methods_Emits_One_Surface_Per_Interface_Method.rs"]
pub mod Proxy_Methods_Emits_One_Surface_Per_Interface_Method;

#[path = "Join/Command_Routes_Join_Routes_To_Their_Command_Source.rs"]
pub mod Command_Routes_Join_Routes_To_Their_Command_Source;

#[path = "Join/A_Route_Without_Its_Command_Produces_No_Row.rs"]
pub mod A_Route_Without_Its_Command_Produces_No_Row;

#[path = "Join/S2_From_Surfaces_Groups_Invocations_Into_Plane_Sequences.rs"]
pub mod S2_From_Surfaces_Groups_Invocations_Into_Plane_Sequences;

#[path = "Join/Shapes_From_Schemas_Maps_Declarations_To_Atoms_And_Shapes.rs"]
pub mod Shapes_From_Schemas_Maps_Declarations_To_Atoms_And_Shapes;

#[path = "Join/Service_Boundaries_Join_Only_When_The_Service_Exists.rs"]
pub mod Service_Boundaries_Join_Only_When_The_Service_Exists;
