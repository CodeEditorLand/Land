//! # Eliminate::Options: the knobs of one inlining pass
//!
//! ## Contract
//!
//! - `Struct`: the resolved arguments of one inlining pass: `Path`, `Glob`,
//!   `MaxSize` and the four switches `InlineComments`, `DryRun`, `Verbose` and
//!   `Reformat`.
//! - `Struct::Default() -> Struct`: `Path` `.`, `Glob` from `Fallback::Glob`,
//!   `MaxSize` from `Fallback::Size`, and every switch `false`.
//! - `MUST` keep every field name PascalCase (mechanism: crate-level
//!   `non_snake_case` allowance).
//!
//! ## Limits
//!
//! - Does not read a command line; `CLI::Eliminate` parses the flags and fills
//!   this value.
//! - Does not validate `Path`, `Glob` or `MaxSize`.
//!
//! Because: the transform receives this value, so one resolution decides the
//! whole pass and the pipeline stays a pure function of its input.

use std::path::PathBuf;

use crate::Fallback::{Glob, Size};

/// The resolved arguments of one inlining pass.
#[derive(Debug, Clone)]
pub struct Struct {
	/// The file or directory to process.
	pub Path:PathBuf,

	/// The glob, relative to `Path`, that selects the files to read.
	pub Glob:String,

	/// The largest AST node count an initialiser may have and still inline.
	pub MaxSize:usize,

	/// When `true`, bindings that carry leading doc comments or attributes
	/// are still eligible for inlining.
	pub InlineComments:bool,

	/// When `true`, show what would change without writing any file.
	pub DryRun:bool,

	/// When `true`, print a line for every binding that is inlined.
	pub Verbose:bool,

	/// When `true`, reformat the whole file after inlining instead of
	/// rewriting only the inlined sites.
	pub Reformat:bool,
}

impl Struct {
	/// The options an inlining pass starts from.
	///
	/// An inherent constructor rather than a `Default` impl: the trait
	/// method spelling is lowercase and every identifier here is PascalCase.
	pub fn Default() -> Self {
		Self {
			DryRun:false,

			Glob:Glob::Const.to_string(),

			InlineComments:false,

			MaxSize:Size::Const,

			Path:PathBuf::from("."),

			Reformat:false,

			Verbose:false,
		}
	}
}
