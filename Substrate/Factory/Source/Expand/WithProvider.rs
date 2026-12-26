//! # Factory::Expand::WithProvider: expand with a build-time provider
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Local>, <Path>, <Provider>) -> Result<String, String>`:
//!   expands one authored source string with a build-time provider for `Bind`.
//! - `MUST` prune `L!` blocks and lexeme imports even when the source carries
//!   no lexeme call (mechanism: the first pass runs on `Prunable`).
//!
//! ## Limits
//!
//! - A lexeme call that remains after 16 passes is refused.

/// Expand one authored source string with a build-time provider for `Bind`.
pub fn Fn(
	Source:&str,

	Local:&[Table],

	Path:&str,

	Provider:&dyn Provider::Trait,
) -> Result<String, String> {
	let Global_Table = Global::Load::Fn()?;

	let mut Local_Map:BBTreeMap<String, Table> = BBTreeMap::new();

	for Each in Local {
		let Name = match &Each.Name {
			Some(Each) => Each.clone(),

			None => String::from("T"),
		};

		Local_Map.insert(Name, Global_Table.Merge(Each));
	}

	let mut Working = Source
		.parse::<Stream>()
		.map_err(|Why| format!("{Path}: lex error: {Why}"))?;

	let mut Pass = 0usize;

	while Pass < 16 {
		let Has_Calls = super::HasLexeme::Fn(&Working, &Local_Map);

		let Needs_Prune = Pass == 0 && super::Prunable::Fn(&Working);

		if !Has_Calls && !Needs_Prune {
			break;
		}

		Working = super::Rewrite::Fn(
			Working,
			&Local_Map,
			&Global_Table,
			Path,
			Provider,
		)?;

		Pass += 1;
	}

	if super::HasLexeme::Fn(&Working, &Local_Map) {
		return Err(format!("{Path}: a lexeme call remains after expansion"));
	}

	Ok(Working.to_string())
}

use bbtree::unsync::BBTreeMap;
use proc_macro2::TokenStream as Stream;
use Lexical::Pipeline::Table::Struct as Table;

use crate::{Global, Provider::Provider};
