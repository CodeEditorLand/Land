//! # LibraryStore::Contract::Capability::Tokens_Of: distinctive tokens of one tree: service ids and symbols and channel, proxy and command ids under its prefixes (length >= 4, no whitespace, capped at 16)

/// Distinctive tokens of one tree: service ids and symbols, channel, proxy and
/// command ids that occur under its prefixes (length >= 4, no whitespace,
/// capped at 16).
pub(super) fn Fn(
	Store: &std::path::Path,

	Tree: &crate::Knowledge::Tree::Type,
) -> Vec<String> {
	let Owned = |Module: &str| {
		Tree.Prefixes.iter().any(|Prefix| {
			Module == Prefix || Module.starts_with(&format!("{Prefix}/"))
		})
	};

	let mut Tokens: bbtree::unsync::BBTreeSet<String> =
		bbtree::unsync::BBTreeSet::new();

	// The four source tables are independent read-only snapshots; read them
	// concurrently on the shared Hosted Rayon pool (wasm sequential) and fold
	// the candidate tokens into the set below; the set order and 16-token cap
	// are unchanged.
	let Read_Table = |Which: u8| -> Vec<String> {
		match Which {
			0 => {
				S!(crate::Contract::Service::Read(Store) |> Default)
					.into_iter()
					.filter(|Each| Owned(&Each.Module))
					.flat_map(|Each| [Each.ID, Each.Symbol])
					.collect()
			},

			1 => {
				S!(crate::Contract::Channel::Read(Store) |> Default)
					.into_iter()
					.filter(|Each| Owned(&Each.Module))
					.map(|Each| Each.ID)
					.collect()
			},

			2 => {
				S!(crate::Contract::Proxy::Read(Store) |> Default)
					.into_iter()
					.filter(|Each| Owned(&Each.Module))
					.map(|Each| Each.ID)
					.collect()
			},

			_ => {
				S!(crate::Contract::Command::Read(Store) |> Default)
					.into_iter()
					.filter(|Each| Owned(&Each.Module))
					.map(|Each| Each.ID)
					.collect()
			},
		}
	};

	#[cfg(not(target_family = "wasm"))]
	let Per_Table: Vec<Vec<String>> =
		Hosted::Execution::Rayon::Map(&[0u8, 1, 2, 3], |Which| {
			Read_Table(*Which)
		});

	#[cfg(target_family = "wasm")]
	let Per_Table: Vec<Vec<String>> =
		[0u8, 1, 2, 3].iter().map(|Which| Read_Table(*Which)).collect();

	for Candidates in Per_Table {
		for Token in Candidates {
			Add_Token::Fn(&mut Tokens, &Token);
		}
	}

	Tokens.into_iter().take(16).collect()
}

use super::*;
