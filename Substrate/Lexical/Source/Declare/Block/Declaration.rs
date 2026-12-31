//! # Lexical::Declare::Block::Declaration: Declaration

/// One atom or shape declaration.
#[derive(Debug, Clone)]
pub struct BlockDeclaration {
	/// True for an `atom`, false for a `shape`.
	pub Is_Atom:bool,

	/// The declared name.
	pub Name:String,

	/// The declared parameter names.
	pub Parameter:Vec<String>,

	/// The declared body.
	pub Body:Body,
}

use crate::Declare::Block::Body::BlockBodyEnumType as Body;
