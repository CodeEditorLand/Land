//! # Projective: committed projection files and their digest gate
//!
//! ## Contract
//!
//! - `Write(<Dir>, <File>, <Text>)` MUST write `<Dir>/Model/<File>` and MUST
//!   refuse an empty file name.
//! - `Write_Changed(<At>, <Text>)` and `Write_Changed_Bytes(<At>, <Bytes>)`
//!   MUST create missing parents, write only when the bytes differ, and answer
//!   whether the file changed.
//! - `Gate(<Dir>, <File>, <Expected>)` MUST refuse a missing or stale
//!   projection and MUST name both digests.
//! - `Digest_Of(<Text>)` MUST delegate to `Compositional::Graph::Digest_Of`;
//!   `Hex(<Bytes>)` MUST return lowercase hex.
//!
//! ## Limits
//!
//! - File writing and gating only; rendering and domain projections stay in
//!   their owners.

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

#[macro_use]
pub mod Template;

pub mod File;

pub mod Render;
