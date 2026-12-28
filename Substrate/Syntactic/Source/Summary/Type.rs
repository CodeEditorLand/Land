//! # Syntactic::Summary::Type: Type

pub mod Count;

pub mod New;

/// What one source file declares.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Struct {

	/// `Rust` or `TypeScript`.
	pub Language:String,

	/// Every declaration, in source order.
	pub Items:Vec<Item>,

	/// Every imported module specifier, in source order.
	pub Imports:Vec<String>,

	/// How many bytes the parser read.
	pub Bytes:usize,
}

use serde::{Deserialize, Serialize};

use crate::Summary::Item::Struct as Item;
