//! # LibraryStore::Contract::Capability::Add_Token

use super::*;

pub(super) fn Fn(Tokens:&mut bbtree::unsync::BBTreeSet<String>, Token:&str) {
	if Token.len() >= 4 && !Token.chars().any(|Each| Each.is_whitespace()) {
		Tokens.insert(Token.to_string());
	}
}
