//! # Tabular::Test::Descriptor: one record family's declaration
//!
//! ## Contract
//!
//! - `Descriptor` MUST carry the family's name, schema, table, subject, reads,
//!   message, title, projection, visibility, event flag, fields, check, count,
//!   ids, key mode, rows, eval and consistent callbacks.
//! - `Key_Mode` MUST expose `Full`, `Summary` and `None` as distinct values.
//! - Each callback MUST be callable with a `&Path` and return the declared
//!   result type.
//!
//! ## Limits
//!
//! - Uses one synthetic descriptor and a scratch path that is never read; the
//!   family macro and generic engine stay in `Store::Foundation::Family`.
//! - Does not test serialization or any ordering of the rows callback.
//!
//! Because: `Descriptor` is the data contract shared between Tabular and
//! Store's family engine, so its field names and callback shapes are pinned.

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

//! Schema index: declares the test leaves under `Descriptor/`; each leaf owns
//! one test.

#[path = "Descriptor/Descriptor_Carries_Every_Declared_Field_And_Callback.rs"]
pub mod Descriptor_Carries_Every_Declared_Field_And_Callback;

#[path = "Descriptor/Key_Mode_Exposes_Three_Distinct_Copyable_Variants.rs"]
pub mod Key_Mode_Exposes_Three_Distinct_Copyable_Variants;

#[path = "Descriptor/Descriptor_Projects_To_Ontology_TypeDescriptor.rs"]
pub mod Descriptor_Projects_To_Ontology_TypeDescriptor;

#[path = "Descriptor/Support.rs"]
pub mod Support;
