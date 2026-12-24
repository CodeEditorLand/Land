//! # Constructive::Test::Binary: target binary resolution order
//!
//! ## Contract
//!
//! - `Requirement::Binary::Fn(<Name>, <Root>, <Release>) -> String` MUST prefer
//!   `Target/debug/<Name>` for a debug build and `Target/release/<Name>` for a
//!   release build.
//! - When the preferred directory lacks the binary, `Fn` MUST fall back to the
//!   other target directory.
//! - When neither directory holds the binary, `Fn` MUST return the bare
//!   `<Name>` so the caller resolves it from `PATH`.
//! - A binary found under `<Root>` MUST be returned as an absolute path.
//! - A target binary named with the platform executable suffix
//!   (`std::env::consts::EXE_SUFFIX`) MUST also be found.
//!
//! ## Limits
//!
//! - Uses a temporary fixture root under the system temp directory and removes
//!   it on drop; it does not test permission errors or non-UTF-8 paths.
//! - The binary file is a placeholder; only path selection is asserted.
//!
//! Because: the resolution order is shared by every Element that spawns a
//! sibling binary.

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

//! Schema index: declares the test leaves under `Binary/`; each leaf owns one
//! test.

#[path = "Binary/a_debug_build_prefers_the_debug_binary.rs"]
pub mod a_debug_build_prefers_the_debug_binary;

#[path = "Binary/a_release_build_prefers_the_release_binary.rs"]
pub mod a_release_build_prefers_the_release_binary;

#[path = "Binary/the_other_directory_is_the_fallback.rs"]
pub mod the_other_directory_is_the_fallback;

#[path = "Binary/a_missing_binary_falls_back_to_the_path.rs"]
pub mod a_missing_binary_falls_back_to_the_path;

#[path = "Binary/a_found_binary_is_absolute.rs"]
pub mod a_found_binary_is_absolute;

#[path = "Binary/the_platform_executable_suffix_is_found.rs"]
pub mod the_platform_executable_suffix_is_found;

#[path = "Binary/Support.rs"]
pub mod Support;
