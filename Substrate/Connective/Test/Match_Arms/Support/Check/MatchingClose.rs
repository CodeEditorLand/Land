//! # Connective::Test::Match_Arms::Support::MatchingClose

pub fn Fn(Tokens:&[Token], Open:usize) -> Option<usize> {
	let mut Stack:Vec<char> = Vec::new();

	let mut i = Open;

	while i < Tokens.len() {
		if Tokens[i].Kind == Kind::Punct {
			match Tokens[i].Text.as_str() {
				"{" => Stack.push('}'),

				"(" => Stack.push(')'),

				"[" => Stack.push(']'),

				"}" | ")" | "]" => {
					let Expected = Stack.pop()?;

					if Tokens[i].Text.chars().next() == Some(Expected) {
						if Stack.is_empty() {
							return Some(i);
						}
					} else {
						return None;
					}
				},

				_ => {},
			}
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
		FindTopLevel::Fn as Find_Top_Level,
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
