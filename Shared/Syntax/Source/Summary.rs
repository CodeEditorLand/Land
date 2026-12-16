//! # Syntax::Summary: what a source file declares, in one shape
//!
//! ## What this is
//!
//! The language-neutral answer: which language, which items it declares, which
//! modules it imports, and how many bytes were read.
//!
//! ## Why it exists
//!
//! Two parsers with two result types would push the difference onto every
//! consumer. One summary means an Element can ask "what is in this file"
//! without knowing whether it is TypeScript or Rust.
//!
//! ## What it refuses
//!
//! - An item without a kind: a name with no classification cannot be filtered,
//!   and filtering is the only thing this summary is for.
//! - A language guessed from content: the language is stated, because a summary
//!   that is unsure what it read is not evidence.

use FactoryMacro::T;

use serde::{Deserialize, Serialize};

/// One declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Item {

	/// `mod`, `struct`, `enum`, `trait`, `fn`, `impl`, `macro`, `class`,
	/// `const`.
	pub Kind:String,

	/// The declared name, or empty when the construct is anonymous (an
	/// `impl`).
	pub Name:String,
}

/// What one source file declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Type {

	/// `Rust` or `TypeScript`.
	pub Language:String,

	/// Every declaration, in source order.
	pub Items:Vec<Item>,

	/// Every imported module specifier, in source order.
	pub Imports:Vec<String>,

	/// How many bytes the parser read.
	pub Bytes:usize,
}

impl Type {

	/// Build a summary, keeping the language and the size.
	pub fn New(
		Language:&str,

		Items:Vec<Item>,

		Imports:Vec<String>,

		Bytes:usize,
	) -> Self {
		Self { Language:Language.to_string(), Items, Imports, Bytes }
	}

	/// How many declarations of one kind the file contains.
	pub fn Count(&self, Kind:&str) -> usize {
		T!(Counted(self.Items, |Each| Each.Kind == Kind))
	}
}
