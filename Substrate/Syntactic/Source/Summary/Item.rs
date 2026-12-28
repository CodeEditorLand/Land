//! # Syntactic::Summary::Item: Item

/// One declaration.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// `mod`, `struct`, `enum`, `trait`, `fn`, `impl`, `macro`, `class`,
	/// `const`.
	pub Kind:String,

	/// The declared name, or empty when the construct is anonymous (an
	/// `impl`).
	pub Name:String,
}

use serde::{Deserialize, Serialize};
