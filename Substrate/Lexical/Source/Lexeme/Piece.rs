//! # Lexical::Lexeme::Piece: an owned token tree
//!
//! ## Contract
//!
//! - Pieces MUST come from `proc_macro2::TokenTree`: leaves carry neutral
//!   `Kind`, spelling, span and jointness; groups carry delimiter and children.
//! - Only `(`, `{`, `[` MUST open a group; non-token input MUST fail in the
//!   lexer before pieces exist.
//!
//! ## Limits
//!
//! - One representation for the in-memory macro face and build-time expansion.
//! - No dependency on a particular Rust parser or syntax tree.

pub mod Convert;

pub mod Text;

pub mod Token;

pub mod Tree;

/// One node of a token tree.
#[derive(Debug, Clone)]
pub enum Enum {
	/// A leaf token.
	Leaf(Leaf),

	/// A delimited group.
	Group(Group),
}

use proc_macro2::{
	Delimiter as Pm_Delimiter,
	Group as Pm_Group,
	Literal as Pm_Literal,
	Punct as Pm_Punct,
	Spacing as Pm_Spacing,
	Span,
	TokenStream as Stream,
	TokenTree as Pm_Tree,
};

use crate::Lexeme::Piece::Token::Leaf::Struct as Leaf;
use crate::Lexeme::Piece::Tree::Group::Struct as Group;
