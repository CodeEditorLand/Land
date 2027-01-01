//! # Factory::Expand::HasLexeme: whether a lexeme call remains
//!
//! ## Contract
//!
//! - `Fn(<Stream>, <Local>) -> bool`: whether any lexeme macro call remains in
//!   a token stream.
//!
//! ## Limits
//!
//! - Private to `Expand`; recurses into nested groups and skips `L!` blocks,
//!   which are lexeme declarations rather than calls and are pruned by
//!   `Rewrite` instead.

/// Whether any lexeme macro call remains in a token stream.
pub(super) fn Fn(Stream:&Stream, Local:&BBTreeMap<String, Table>) -> bool {

	let Tokens:Vec<Pm_Tree> = Stream.clone().into_iter().collect();

	let mut Index = 0usize;

	while Index < Tokens.len() {
		if let Some((_, End)) = super::LAt::Fn(&Tokens, Index) {
			Index = End;

			continue;
		}

		if super::CallAt::Fn(&Tokens, Index, Local).is_some() {
			return true;
		}

		if let Pm_Tree::Group(Group) = &Tokens[Index] {
			if super::HasLexeme::Fn(&Group.stream(), Local) {
				return true;
			}
		}

		Index += 1;
	}

	false
}

use bbtree::unsync::BBTreeMap;

use proc_macro2::{TokenStream as Stream, TokenTree as Pm_Tree};

use Lexical::Pipeline::Table::PipelineTable as Table;
