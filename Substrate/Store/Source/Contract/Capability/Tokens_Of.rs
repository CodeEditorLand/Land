//! # LibraryStore::Contract::Capability::Tokens_Of

/// Distinctive tokens of one tree: service ids and symbols, channel, proxy and
/// command ids that occur under its prefixes (length >= 4, no whitespace,
/// capped at 16).
pub(super) fn Fn(
	Store:&std::path::Path,

	Tree:&crate::Knowledge::Tree::Type,
) -> Vec<String> {

	let Owned = |Module:&str| {
		Tree.Prefixes.iter().any(|Prefix| {
			Module == Prefix || Module.starts_with(&format!("{Prefix}/"))
		})
	};

	let mut Tokens:bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	for Each in S!(crate::Contract::Service::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token::Fn(&mut Tokens, &Each.ID);

			Add_Token::Fn(&mut Tokens, &Each.Symbol);
		}
	}

	for Each in S!(crate::Contract::Channel::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token::Fn(&mut Tokens, &Each.ID);
		}
	}

	for Each in S!(crate::Contract::Proxy::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token::Fn(&mut Tokens, &Each.ID);
		}
	}

	for Each in S!(crate::Contract::Command::Read(Store) |> Default) {
		if Owned(&Each.Module) {
			Add_Token::Fn(&mut Tokens, &Each.ID);
		}
	}

	Tokens.into_iter().take(16).collect()
}

use super::*;
