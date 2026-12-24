//! # LibraryStore::Test::S2Cell: 16-hex keys, level/face/parent/token arithmetic and the store round-trip
//!
//! ## Contract
//!
//! - `S2::Family::Cell::Defaults()` MUST return six level-0 face roots with
//!   empty `Parent`, each valid.
//! - `Spatial::Cell::Tree::Child::Fn(<Cell>, <Index>)` and
//!   `Spatial::Cell::Address::Parse_Key::Fn(<Key>)` MUST compute level, face,
//!   parent and token; `Spatial::Cell::Embed::Key_Of::Fn(<Text>, <Level>)` MUST
//!   deterministically embed text at a level, and `Child` MUST refuse an index
//!   outside 0..3 (mechanism: `Result`/`Option`).
//! - `Spatial::Cell::Tree::Contains::Fn(<Ancestor>, <Cell>)` and
//!   `Range`/`Range_Of` MUST select the subtree; `Cell_Of_Path(<Parts>)` MUST
//!   make each prefix the ancestor cell and MUST refuse a path exceeding the
//!   level limit (mechanism: `Result`).
//! - `S2::Family::Cell::Validate` MUST refuse a wrong level, face, parent,
//!   token or stale digest (mechanism: `Result`).
//! - `S2::Family::Cell::Write`/`Read` MUST round-trip the six defaults.
//!
//! ## Limits
//!
//! - Fixed keys and paths are used; exhaustive S2 geometry, Hilbert ordering
//!   and every invalid key shape are not covered.
//! - `Parse_Key` refusal is checked for non-hex and wrong-length text only.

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

#[path = "S2Cell/The_Six_Face_Roots_Validate.rs"]
pub mod The_Six_Face_Roots_Validate;

#[path = "S2Cell/A_Child_Cell_Computes_Its_Level_Parent_And_Token.rs"]
pub mod A_Child_Cell_Computes_Its_Level_Parent_And_Token;

#[path = "S2Cell/Child_And_Key_Of_Embed_Text_At_A_Level.rs"]
pub mod Child_And_Key_Of_Embed_Text_At_A_Level;

#[path = "S2Cell/Range_And_Contains_Select_A_Subtree.rs"]
pub mod Range_And_Contains_Select_A_Subtree;

#[path = "S2Cell/Cell_Of_Path_Makes_A_Prefix_The_Ancestor_Cell.rs"]
pub mod Cell_Of_Path_Makes_A_Prefix_The_Ancestor_Cell;

#[path = "S2Cell/A_Key_That_Is_Not_16_Hex_Is_Refused.rs"]
pub mod A_Key_That_Is_Not_16_Hex_Is_Refused;

#[path = "S2Cell/A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused.rs"]
pub mod A_Wrong_Level_Face_Parent_Token_Or_Digest_Is_Refused;

#[path = "S2Cell/Cells_Round_Trip_Through_The_Store.rs"]
pub mod Cells_Round_Trip_Through_The_Store;
