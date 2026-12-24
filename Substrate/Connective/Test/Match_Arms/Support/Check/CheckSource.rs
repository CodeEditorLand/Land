//! # Connective::Test::Match_Arms::Support::CheckSource: One file's checker: rows declared in tables versus hand-written arms.

pub fn Fn(Source:&str) -> Vec<Duplicate> {
	let Tokens = Tokenize(Source);
	let (Rows, Marked) = Collect_Tables(&Tokens);

	let mut Declared:BBTreeMap<String, usize> = BBTreeMap::new();
	for (Literal, Line) in Rows {
		Declared.entry(Literal).or_insert(Line);
	}

	let mut Duplicates = Vec::new();
	for (Literal, Line) in Collect_Hand_Written_Arms(&Tokens, &Marked) {
		if let Some(Row_Line) = Declared.get(&Literal) {
			Duplicates.push(Duplicate {
				File:String::new(),
				Line,
				Literal,
				Row_Line:*Row_Line,
			});
		}
	}

	Duplicates
}

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;

use crate::Support::Contract::Kind::Enum as Kind;
use crate::Support::Contract::Token::Struct as Token;
use crate::Support::Contract::Duplicate::Struct as Duplicate;
use crate::Support::Check::CollectTables::Fn as Collect_Tables;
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
