//! # Connective::Test::Match_Arms::Support::MatchingClose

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
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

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
