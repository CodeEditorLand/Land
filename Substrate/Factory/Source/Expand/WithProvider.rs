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
	Source: &str,

	Local: &[Table],

	Path: &str,

	Provider: &dyn Provider::ProviderProvider,
) -> Result<String, String> {
	let Global_Table = Global::Load::Fn()?;

	let mut Local_Map: BBTreeMap<String, Table> = BBTreeMap::new();

	for Each in Local {
		let Name = match &Each.Body.Name {
			Some(Each) => Each.clone(),

			None => String::from("T"),
		};

		Local_Map.insert(Name, Merge_Table(&Global_Table, Each));
	}

	let mut Working = Source
		.parse::<Stream>()
		.map_err(|Why| format!("{Path}: lex error: {Why}"))?;

	let mut Pass = 0usize;

	while Pass < 16 {
		if !super::HasLexeme::Fn(&Working, &Local_Map)
			&& !(Pass == 0 && super::Prunable::Fn(&Working))
		{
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
use Lexical::Pipeline::Table::{
	Merge::Fn as Merge_Table,
	PipelineTable as Table,
};

use crate::{Global, Provider::Provider};
