//! # Kernel::Test::Lens: get, set and modify a part through a lens
//!
//! ## Contract
//!
//! - `Lens::New(<Get>, <Set>)` MUST build a lens from a getter and a setter.
//! - `Get(&<Whole>)` MUST read the part without mutating the whole.
//! - `Set(&mut <Whole>, <Value>)` MUST write the part and leave sibling fields
//!   unchanged.
//! - `Modify(&mut <Whole>, <Fn>)` MUST read the part, apply `<Fn>` and write
//!   the result back.
//! - A lens MUST be `Copy`: copying it and setting through the copy MUST be
//!   visible through the original lens.
//!
//! ## Limits
//!
//! - Tests only `Person` with `Name` and `Age` fields; it does not cover lenses
//!   over nested structures or fallible getters.
//!
//! Because: the `Lens` pair is exercised through field lenses so read, write
//! and composition semantics are pinned in one place.
//!
//! Schema index: declares the test leaves under `Lens/` and the shared `Support`
//! fixture; each leaf owns one test.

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

#[path = "Lens/Get_Reads_The_Part_Without_Mutating.rs"]
pub mod Get_Reads_The_Part_Without_Mutating;

#[path = "Lens/Lens_Is_Copy_And_Keeps_Its_Pair.rs"]
pub mod Lens_Is_Copy_And_Keeps_Its_Pair;

#[path = "Lens/Modify_Reads_Then_Writes.rs"]
pub mod Modify_Reads_Then_Writes;

#[path = "Lens/Set_Writes_The_Part.rs"]
pub mod Set_Writes_The_Part;

mod Support;
