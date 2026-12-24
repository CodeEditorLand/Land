//! # Evidential: one record vocabulary and the tab join
//!
//! ## Contract
//!
//! - `Record::Word::Enum::All()` enumerates every record word;
//!   `Record::Word::Enum::Parse(<Name>)` returns the matching word or `None`.
//! - `Record::Join::Fn(<Record>, <Field>)` MUST join fields with tabs and MUST
//!   fold tabs/newlines/CR in each field to spaces.
//! - `Record::Text::Fn(<Word>, <Field>)` / `Record::Nested::Fn(<Word>,
//!   <Field>)` MUST render one line; `Record::Nested::Fn` prefixes one tab.
//! - `Record::Refused::Fn(<Subject>, <Word>, <Detail>)` MUST render
//!   `warn\t<subject>\t<word>\t<detail>` with cleaned fields.
//! - `Message::Check::Fn`/`Message::Code::Fn`/`Message::ID::Fn` MUST refuse
//!   empty, multi-line or malformed message ids.
//! - `Field::Clean::Fn` folds tabs/newlines/CR to spaces;
//!   `Field::Single_Line::Fn` answers whether a field is already one line.
//!
//! ## Limits
//!
//! - No I/O, redb, Tauri, syn/OXC or product names; one record is one line.
//! - The vocabulary names records; it does not decide when a producer emits
//!   one.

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

pub mod Field;

pub mod Message;

pub mod Record;
