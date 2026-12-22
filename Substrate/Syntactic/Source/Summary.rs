//! # Syntactic::Summary: what a source file declares, in one shape
//!
//! ## Contract
//!
//! - One summary MUST carry language, declared items, imported modules and
//!   bytes read.
//! - An item without a kind MUST be refused; a language guessed from content
//!   MUST be refused (language is stated).
//!
//! ## Limits
//!
//! - One shape for TypeScript and Rust; consumers do not know the parser.
//! - Filtering is the only purpose of the summary.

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
		Self { Bytes, Imports, Items, Language:Language.to_string() }
	}

	/// How many declarations of one kind the file contains.
	pub fn Count(&self, Kind:&str) -> usize {
		S!(Counted(self.Items, |Each| Each.Kind == Kind))
	}
}
