//! # LibraryStore::Test::Freeze: sealed constants and their variant lock
//!
//! ## Contract
//!
//! - `Freeze::Write(<At>, <Rows>)` MUST refuse a row whose `Digest` does not
//!   match `Freeze::Digest_For(<Row>)` (mechanism: `Result`).
//! - `Freeze::For_Variant(<At>, <Variant>)` MUST return only that variant's
//!   rows, and `Freeze::Set_Digest(<Rows>)` MUST summarize them for a lock.
//! - `Lock::Write(<At>, <Rows>)` MUST refuse a lock whose digest does not match
//!   the variant's current freeze set (mechanism: `Result`).
//! - `Lock::Verify(<At>)` MUST accept a fresh lock and MUST refuse after the
//!   freeze set changes.
//! - A lock written in the same transaction MUST see uncommitted freezes.
//! - `Freeze::Derive(<At>)` MUST read `product.json`, overlay matching `Env`
//!   rows, and emit one platform freeze per flag, streaming a large descriptor
//!   and preserving malformed-descriptor error text.
//!
//! ## Limits
//!
//! - The derive test pins the fixture's 11 platform flags and OS-dependent
//!   `isMacintosh` value; missing or malformed `product.json` is not covered.
//! - Only one variant (`macos-arm64-desktop`) and a `Server` fixture row are
//!   exercised.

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

#[path = "Freeze/a_freeze_is_self_sealing.rs"]
pub mod a_freeze_is_self_sealing;

#[path = "Freeze/a_lock_pins_the_variant_freeze_set.rs"]
pub mod a_lock_pins_the_variant_freeze_set;

#[path = "Freeze/a_lock_in_the_same_transaction_sees_uncommitted_freezes.rs"]
pub mod a_lock_in_the_same_transaction_sees_uncommitted_freezes;

#[path = "Freeze/lock_verify_detects_a_changed_freeze.rs"]
pub mod lock_verify_detects_a_changed_freeze;

#[path = "Freeze/derive_reads_the_product_descriptor_and_overlays_env.rs"]
pub mod derive_reads_the_product_descriptor_and_overlays_env;

#[path = "Freeze/derive_streams_large_product_descriptor.rs"]
pub mod derive_streams_large_product_descriptor;

#[path = "Freeze/platform_flags_follow_the_build_target.rs"]
pub mod platform_flags_follow_the_build_target;
