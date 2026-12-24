//! # Connective::Test::Match_Arms::Support::FindTopLevel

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
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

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
