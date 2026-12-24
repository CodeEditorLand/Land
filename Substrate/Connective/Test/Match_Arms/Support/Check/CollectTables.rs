//! # Connective::Test::Match_Arms::Support::CollectTables: Collect row key literals from `Lookup!`/`Trigger!`/`Routes!`/`Keyed!`
//!
//! `Rows: { ... }` blocks and mark their pattern tokens as table-owned.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;

use crate::Support::Contract::Kind::Enum as Kind;
use crate::Support::Contract::Token::Struct as Token;
use crate::Support::Contract::Duplicate::Struct as Duplicate;
use crate::Support::Check::CheckSource::Fn as Check_Source;
use crate::Support::Check::CollectRows::Fn as Collect_Rows;
use crate::Support::Check::CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms;
use crate::Support::Check::AtArrow::Fn as At_Arrow;
use crate::Support::Check::FindTopLevel::Fn as Find_Top_Level;
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

pub fn Fn(Tokens:&[Token]) -> (Vec<(String, usize)>, Vec<bool>) {
	let mut Rows = Vec::new();
	let mut Marked = vec![false; Tokens.len()];

	let mut i = 0usize;
	while i < Tokens.len() {
		if !(Tokens[i].Kind == Kind::Ident
			&& matches!(
				Tokens[i].Text.as_str(),
				"Lookup" | "Trigger" | "Routes" | "Keyed"
			)
			&& i + 2 < Tokens.len()
			&& Tokens[i + 1].Kind == Kind::Punct
			&& Tokens[i + 1].Text == "!"
			&& Tokens[i + 2].Kind == Kind::Punct
			&& matches!(Tokens[i + 2].Text.as_str(), "{" | "(" | "["))
		{
			i += 1;
			continue;
		}

		let Macro_Name = Tokens[i].Text.clone();
		let Open = i + 2;
		let Some(Close) = Matching_Close(Tokens, Open) else {
			i += 1;
			continue;
		};

		let mut k = Open + 1;
		while k + 2 < Close {
			if Tokens[k].Kind == Kind::Ident
				&& Tokens[k].Text == "Rows"
				&& Tokens[k + 1].Kind == Kind::Punct
				&& Tokens[k + 1].Text == ":"
				&& Tokens[k + 2].Kind == Kind::Punct
				&& Tokens[k + 2].Text == "{"
			{
				let Rows_Open = k + 2;
				if let Some(Rows_Close) = Matching_Close(Tokens, Rows_Open) {
					Collect_Rows(
						Tokens,
						&Macro_Name,
						Rows_Open + 1,
						Rows_Close,
						&mut Rows,
						&mut Marked,
					);
				}
				break;
			}
			k += 1;
		}

		i += 1;
	}

	(Rows, Marked)
}
