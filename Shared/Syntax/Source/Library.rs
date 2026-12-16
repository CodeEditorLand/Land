//! # Syntax: one source file, one summary
//!
//! ## What this is
//!
//! The capability every Element needs and none owned: read a source file, say
//! what it declares and what it imports. TypeScript is parsed with OXC - the
//! same parser Rest already uses - and Rust with syn, because until now nothing
//! in the Element set could read Rust at all.
//!
//! ## Why it exists
//!
//! Two languages, two parsers, one shape. An Element that wants to know what
//! its own source contains should not have to know which crate parses it, and a
//! second hand-rolled scan over the same files is the repetition this crate
//! exists to prevent.
//!
//! ## What it refuses
//!
//! - An unknown extension: guessing a language from content is how a `.d.ts`
//!   gets read as JavaScript and a `.tsx` as a script.
//! - A file that does not parse: a summary of a broken file is a summary of the
//!   parser's recovery, not of the source.
//! - A missing file: reported, never treated as empty source.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

use std::{fmt, path::Path};

#[macro_use]
extern crate FactoryMacro;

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
	if !Path.is_file() {
		return Err(Fault::Missing(Path.display().to_string()));
	}

	let Text = T!(
		std::fs::read_to_string(Path) |> Context(Path.display())
	)
	.map_err(Fault::Read)?;

	let Extension = T!(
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
