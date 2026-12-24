//! # Connective::Test::Match_Arms::Support::AtArrow

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;

use crate::Support::Contract::Kind::Enum as Kind;
use crate::Support::Contract::Token::Struct as Token;
use crate::Support::Contract::Duplicate::Struct as Duplicate;
use crate::Support::Check::CheckSource::Fn as Check_Source;
use crate::Support::Check::CollectTables::Fn as Collect_Tables;
use crate::Support::Check::CollectRows::Fn as Collect_Rows;
use crate::Support::Check::CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms;
use crate::Support::Check::FindTopLevel::Fn as Find_Top_Level;
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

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
