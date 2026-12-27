//! # Hosted::Test::Behavior: regression gates for reviewed edge cases
//!
//! ## Contract
//!
//! - `Code::EnvKey::Fn` MUST try every prefix when an earlier prefix matches
//!   but its tail is invalid.
//! - `ExtHostRPC::Split` MUST refuse a method segment containing `/`.
//! - `Text::Splice` MUST refuse edits whose boundaries split a UTF-8 character.
//! - `Text::Splice` MUST refuse equal zero-length spans at one offset while
//!   still allowing adjacent edits.
//! - `Markdown::Table::Format::Fn` MUST close an element whose only child is
//!   whitespace-only text.
//! - `Markdown::Table::Row` and `Markdown::Table::Rule` MUST not panic when
//!   fewer widths than cells/alignments are supplied.
//! - `File::Canonical::Fn` MUST drop a Windows `\\?\` verbatim disk prefix and
//!   MUST still fall back to the original path when canonicalisation fails.
//! - `File::Canonical::Fn` MUST keep a Windows verbatim prefix on a reserved
//!   multi-dot device name (`CON.tar.gz`).
//!
//! ## Limits
//!
//! - Focused regression cases only; broader module behavior is covered by the
//!   per-module test files.
//!
//! Schema index: declares the category modules `Code`, `ExtHostRPC`, `File`,
//! `Markdown` and `Text`, and the shared `Support` fixture; each leaf owns one
//! test.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "Behavior/Code.rs"]
pub mod Code;

#[path = "Behavior/ExtHostRPC.rs"]
pub mod ExtHostRPC;

#[path = "Behavior/File.rs"]
pub mod File;

#[path = "Behavior/Markdown.rs"]
pub mod Markdown;

#[path = "Behavior/Text.rs"]
pub mod Text;

mod Support;
