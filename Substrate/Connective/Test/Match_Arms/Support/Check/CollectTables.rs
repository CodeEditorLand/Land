//! # Connective::Test::Match_Arms::Support::CollectTables: Collect row key literals from `Lookup!`/`Trigger!`/`Routes!`/`Keyed!`
//!
//! `Rows: { ... }` blocks and mark their pattern tokens as table-owned.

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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::Support::{
	Check::{
		AtArrow::Fn as At_Arrow,
		CheckSource::Fn as Check_Source,
		CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms,
		CollectRows::Fn as Collect_Rows,
		FindTopLevel::Fn as Find_Top_Level,
		MatchingClose::Fn as Matching_Close,
		SplitTopLevel::Fn as Split_Top_Level,
	},
	Contract::{
		Allowlisted::Const as Allowlisted,
		Duplicate::ContractDuplicate as Duplicate,
		Kind::ContractKindEnum as Kind,
		Token::ContractToken as Token,
	},
	Scan::{
		LandRoot::Fn as Land_Root,
		Tokenize::Fn as Tokenize,
		WalkRustFiles::Fn as Walk_Rust_Files,
	},
};
