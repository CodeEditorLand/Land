//! # Factory::Expand::CallAt: match a lexeme call
//!
//! ## Contract
//!
//! - `Fn(<Tokens>, <Start>, <Local>) -> Option<(usize, usize, String, Group)>`:
//!   matches a lexeme call starting at `Start`: returns `(start, end, name,
//!   group)`.
//!
//! ## Limits
//!
//! - Private to `Expand`; accepts `T!` or a loaded local lexeme name.

/// Match a lexeme call starting at `Start`: returns `(start, end, name,
/// group)`.
pub(super) fn Fn(
	Tokens:&[Pm_Tree],

	Start:usize,

	Local:&BBTreeMap<String, Table>,
) -> Option<(usize, usize, String, Pm_Group)> {

	let mut Index = Start;

	let mut Name = match Tokens.get(Index) {
		Some(Pm_Tree::Ident(Each)) => Each.to_string(),

		_ => return None,
	};

	Index += 1;

	while matches!(Tokens.get(Index), Some(Pm_Tree::Punct(Each)) if Each.as_char() == ':')

		&& matches!(Tokens.get(Index + 1), Some(Pm_Tree::Punct(Each)) if Each.as_char() == ':')

	{
		let Some(Pm_Tree::Ident(Each)) = Tokens.get(Index + 2) else {
			break;
		};

		Name = Each.to_string();

		Index += 3;
	}

	if !(Name == "T" || Local.contains_key(&Name)) {
		return None;
	}

	if !(match Tokens.get(Index) {
		Some(Pm_Tree::Punct(Each)) if Each.as_char() == '!' => true,

		_ => false,
	}) {
		return None;
	}

	Some((
		Start,

		Index + 2,

		Name,

		match Tokens.get(Index + 1) {
			Some(Pm_Tree::Group(Each)) => Each.clone(),

			_ => return None,
		},
	))
}

use bbtree::unsync::BBTreeMap;

use proc_macro2::{Group as Pm_Group, TokenTree as Pm_Tree};

use Lexical::Pipeline::Table::PipelineTable as Table;
