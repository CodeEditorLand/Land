//! # Lexicon::Compile: read `L!` blocks from Rust source
//!
//! ## What this is
//!
//! Parses a Rust source string with the rowan-based `syntax` crate, finds
//! every `L!` macro call and turns its token tree into a compiled `Table`.
//!
//! ## Why it exists
//!
//! The lexicon declarations live in ordinary Rust files (`L! { ... }`), so
//! the compiler starts from the lossless CST the rest of Factory uses. One
//! path reads both the shared definition and each Element's local lexemes.
//!
//! ## What it refuses
//!
//! - Source with syntax errors: returned with the first error.
//! - No `L!` block: named as a refusal.
//! - A block that fails the definition grammar or the fold.

use syntax::{AstNode, Edition, SourceFile, SyntaxKind};

use crate::Block::{Block, Fn as Parse_Block};
use crate::Piece;
use crate::Table::{From_Block, Table};

/// Every `L!` block in one source file, compiled in source order.
pub fn All(Source:&str) -> Result<Vec<Table>, String> {
	let Parsed = SourceFile::parse(Source, Edition::Edition2024);

	if let Some(First) = Parsed.errors().first() {
		return Err(format!("syntax error: {First:?}"));
	}

	let Tree = Parsed.tree();

	let mut Output = Vec::new();

	for Node in Tree.syntax().descendants() {
		if Node.kind() != SyntaxKind::MACRO_CALL {
			continue;
		}

		let Some(Call) = syntax::ast::MacroCall::cast(Node) else {
			continue;
		};

		let Path = match Call.path() {
			Some(Each) => Each.syntax().text().to_string(),

			None => continue,
		};

		let Last = Path.rsplit("::").next().unwrap_or("");

		if Last != "L" {
			continue;
		}

		let Some(Token_Tree) = Call.token_tree() else {
			continue;
		};

		let Some(Group) = Piece::From_Node(Token_Tree.syntax()) else {
			continue;
		};

		let Block = Parse_Block(&Group.Pieces)?;

		Output.push(From_Block(Block)?);
	}

	Ok(Output)
}

/// The first `L!` block in one source file.
pub fn Fn(Source:&str) -> Result<Table, String> {
	let mut All = All(Source)?;

	match All.is_empty() {
		true => Err(String::from("no `L! { ... }` block found")),

		false => Ok(All.remove(0)),
	}
}

/// Parse one block body without a wrapping file (for tests and tooling).
pub fn Body(Pieces:&[Piece::Piece]) -> Result<Block, String> {
	Parse_Block(Pieces)
}
