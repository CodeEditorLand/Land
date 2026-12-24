//! # Composite::Test::Version: version parsing, ordering and compatibility
//!
//! ## Contract
//!
//! - `Version::Parse` MUST accept canonical `major.minor[.patch]` text and MUST
//!   refuse empty, non-numeric, signed, whitespace, over-long and leading-zero
//!   forms.
//! - `Version::Text`/`Parse` MUST round-trip and keep the digest stable;
//!   `Check` MUST accept parsed values.
//! - Ordering MUST treat an absent patch as `0`, so `0.1 == 0.1.0`.
//! - `Compatible_With` MUST require the same major and a consumer minor no
//!   greater than the provider minor; an equal minor also requires the consumer
//!   patch to be no greater than the provider patch.
//!
//! ## Limits
//!
//! - Fixed examples only; no registry, feature negotiation or I/O.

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

//! Schema index: declares the test leaves under `Version/`; each leaf owns one
//! test.
#[path = "Version/Version_Text_Round_Trips.rs"]
pub mod Version_Text_Round_Trips;

#[path = "Version/Version_Parse_Refuses_Invalid_Text.rs"]
pub mod Version_Parse_Refuses_Invalid_Text;

#[path = "Version/Version_Orders_By_Components.rs"]
pub mod Version_Orders_By_Components;

#[path = "Version/Version_Compatibility_Requires_Same_Major.rs"]
pub mod Version_Compatibility_Requires_Same_Major;

#[path = "Version/Version_Compatibility_Checks_Patch_At_Equal_Minor.rs"]
pub mod Version_Compatibility_Checks_Patch_At_Equal_Minor;
