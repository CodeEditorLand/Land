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

use crate::Support::{
	Check::{
		AtArrow::Fn as At_Arrow,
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
