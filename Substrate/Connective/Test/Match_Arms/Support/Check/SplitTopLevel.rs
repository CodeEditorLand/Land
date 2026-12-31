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

use crate::Support::{
	Check::{
		AtArrow::Fn as At_Arrow,
		CheckSource::Fn as Check_Source,
		CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms,
		CollectRows::Fn as Collect_Rows,
		CollectTables::Fn as Collect_Tables,
		FindTopLevel::Fn as Find_Top_Level,
		MatchingClose::Fn as Matching_Close,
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
