//! # Evidential::Test::Round: word round-trips, cleaned lines and message rules
//!
//! ## Contract
//!
//! - Every `Record::Word::Enum` MUST round-trip through `Name()`/`Parse()`.
//! - `Record::Text::Fn(<Word>, <Fields>)` MUST render a tab-separated one-line
//!   record with cleaned fields; `Record::Nested::Fn` MUST prefix a tab;
//!   `Record::Refused::Fn` MUST render the `warn\t<Subject>\t<Word>\t<Detail>`
//!   form.
//! - `Field::Clean::Fn(<Text>)` MUST collapse tabs, newlines and carriage
//!   returns to single spaces; `Record::Join::Fn(<Kind>, <Fields>)` MUST join
//!   kind and fields with tabs.
//! - `Record::Error_Line::Fn(<ID>, <Code>, <Subject>, <Detail>)` MUST render
//!   the `error\t<ID>\t<Code>\t<Subject>\t<Detail>` form.
//! - `Message::Check::Fn(<Text>)` MUST refuse empty text, multi-line text, a
//!   trailing period, an uppercase `FATAL:` prefix and `Cannot` phrasing
//!   (mechanism: `Result`).
//! - `Message::Code::Fn(<Code>)` MUST accept `Land.<Part>.<Part>` and MUST
//!   refuse a non-`Land` root or an empty segment (mechanism: `Result`).
//! - `Message::ID::Fn(<ID>)` MUST accept lowercase-hyphen identifiers and MUST
//!   refuse uppercase, underscore or leading-hyphen forms (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - Covers only the listed message shapes and sample inputs; arbitrary prose
//!   is not classified.
//! - No store, file or network access.
//!
//! Because: diagnostic lines and message identifiers are parsed by other
//! tools, so their spelling rules are enforced at construction.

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

mod Message;

mod Records;

mod Words;
