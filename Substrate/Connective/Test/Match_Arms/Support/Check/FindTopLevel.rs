//! # Connective::Test::Match_Arms::Support::FindTopLevel

pub fn Fn<F:Fn(&Token) -> bool>(
	Tokens:&[Token],

	Start:usize,

	End:usize,

	Predicate:F,
) -> Option<usize> {
	let mut Depth = 0usize;

	let mut i = Start;

	while i < End {
		if Tokens[i].Kind == Kind::Punct {
			match Tokens[i].Text.as_str() {
				"(" | "[" | "{" => Depth += 1,

				")" | "]" | "}" => Depth = Depth.saturating_sub(1),

				_ => {},
			}
		}

		if Depth == 0 && Predicate(&Tokens[i]) {
			return Some(i);
		}

		i += 1;
	}

	None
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
