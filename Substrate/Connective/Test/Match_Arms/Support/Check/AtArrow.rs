//! # Connective::Test::Match_Arms::Support::AtArrow

pub fn Fn(Tokens:&[Token], From:usize) -> bool {
	if From + 1 < Tokens.len()
		&& Tokens[From].Kind == Kind::Punct
		&& Tokens[From].Text == "="
		&& Tokens[From + 1].Kind == Kind::Punct
		&& Tokens[From + 1].Text == ">"
	{
		return true;
	}

	if From < Tokens.len()
		&& Tokens[From].Kind == Kind::Ident
		&& Tokens[From].Text == "if"
	{
		let mut Depth = 0usize;

		let mut k = From + 1;

		while k + 1 < Tokens.len() {
			if Tokens[k].Kind == Kind::Punct {
				match Tokens[k].Text.as_str() {
					"(" | "[" | "{" => Depth += 1,

					")" | "]" | "}" => {
						if Depth == 0 {
							return false;
						}

						Depth -= 1;
					},

					"," if Depth == 0 => return false,

					"=" if Depth == 0
						&& Tokens[k + 1].Kind == Kind::Punct
						&& Tokens[k + 1].Text == ">" =>
					{
						return true;
					},

					_ => {},
				}
			}

			k += 1;
		}
	}

	false
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::Support::{
	Check::{
		CheckSource::Fn as Check_Source,
		CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms,
		CollectRows::Fn as Collect_Rows,
		CollectTables::Fn as Collect_Tables,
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
