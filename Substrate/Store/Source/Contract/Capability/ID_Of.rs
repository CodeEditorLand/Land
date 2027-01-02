//! # LibraryStore::Contract::Capability::ID_Of: the capability id for a tree id: each `-`/`_` part capitalised

/// The capability id for a tree id: each `-`/`_` part capitalised.
pub(super) fn Fn(Tree: &str) -> String {
	Lexical::Lexeme::Token::Pascal::Fn(Tree)
}

use super::*;
