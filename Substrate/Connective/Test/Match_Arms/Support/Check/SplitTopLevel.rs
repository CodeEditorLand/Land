//! # Connective::Test::Match_Arms::Support::SplitTopLevel

pub fn Fn(
	Tokens:&[Token],
	Start:usize,
	End:usize,
	Sep:&str,
) -> Vec<(usize, usize)> {
	let mut Parts = Vec::new();
	let mut Depth = 0usize;
	let mut Part_Start = Start;

	for i in Start..End {
		if Tokens[i].Kind == Kind::Punct {
			match Tokens[i].Text.as_str() {
				"(" | "[" | "{" => Depth += 1,
				")" | "]" | "}" => Depth = Depth.saturating_sub(1),
				_ if Tokens[i].Text == Sep && Depth == 0 => {
					Parts.push((Part_Start, i));
					Part_Start = i + 1;
				},
				_ => {},
			}
		}
	}

	Parts.push((Part_Start, End));
	Parts
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;

use crate::Support::Contract::Kind::Enum as Kind;
use crate::Support::Contract::Token::Struct as Token;
use crate::Support::Contract::Duplicate::Struct as Duplicate;
use crate::Support::Check::CheckSource::Fn as Check_Source;
use crate::Support::Check::CollectTables::Fn as Collect_Tables;
use crate::Support::Check::CollectRows::Fn as Collect_Rows;
use crate::Support::Check::CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms;
use crate::Support::Check::AtArrow::Fn as At_Arrow;
use crate::Support::Check::FindTopLevel::Fn as Find_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;
