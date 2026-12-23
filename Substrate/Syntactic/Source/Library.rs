//! # Syntactic: one source file, one summary
//!
//! ## Contract
//!
//! - `Summary::Fn(<Path>)` MUST parse TypeScript with OXC and Rust with syn and
//!   return declarations/imports in one shape.
//! - `TypeScript::SourceType` MUST be the one extension-to-`SourceType`
//!   mapping, and `TypeScript::Parse` the one OXC parse and diagnostic boundary
//!   every Element calls.
//! - An unknown extension MUST be refused, never guessed.
//! - A file that does not parse or is missing MUST be reported, never treated
//!   as empty source.
//!
//! ## Limits
//!
//! - `Summary::Fn` reads source only; no type checking, no execution, no
//!   project graph. `TypeScript::Validate` is the one shared tsrs type-check
//!   gate for generated TypeScript.
//! - Two parsers, one summary; each Element depends on this crate rather than
//!   rolling its own scan.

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

use std::{fmt, path::Path};

#[macro_use]
pub mod Template;

pub mod Rust;

pub mod Summary;

pub mod TypeScript;

/// What stopped a file from being read as a tree.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Fault {
	Missing(String),

	Read(String),

	Unknown(String),

	Parse(String),
}

impl fmt::Display for Fault {
	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Missing(At) => write!(Form, "source absent: `{At}`"),

			Fault::Read(Why) => write!(Form, "source unreadable: {Why}"),

			Fault::Unknown(Extension) => {
				write!(Form, "no parser for extension `{Extension}`")
			},

			Fault::Parse(Why) => write!(Form, "source does not parse: {Why}"),
		}
	}
}

/// Parse one file, choosing the backend by extension.
pub fn Fn(Path:&Path) -> Result<Summary::Type, Fault> {
	S!(Guard(Path.is_file(), Fault::Missing(Path.display().to_string())));

	let Text = S!(
		std::fs::read_to_string(Path) |> Context(Path.display())
	)
	.map_err(Fault::Read)?;

	let Extension = S!(
		Path.extension()
			|> Map(|Each| Each.to_string_lossy().to_lowercase())
			|> Default
	);

	match Extension.as_str() {
		"rs" => Rust::Fn(&Text),

		"ts" | "tsx" | "mts" | "cts" | "js" | "jsx" | "mjs" | "cjs" => {
			TypeScript::Fn(&Text)
		},

		Other => Err(Fault::Unknown(Other.to_string())),
	}
}
