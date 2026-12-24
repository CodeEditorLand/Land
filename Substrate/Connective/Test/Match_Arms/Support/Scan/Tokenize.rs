//! # Connective::Test::Match_Arms::Support::Tokenize

pub fn Fn(Source:&str) -> Vec<Token> {
	let Chars:Vec<char> = Source.chars().collect();
	let mut Tokens = Vec::new();
	let mut i = 0usize;
	let mut Line = 1usize;

	while i < Chars.len() {
		let c = Chars[i];

		if c == '\n' {
			Line += 1;
			i += 1;
			continue;
		}
		if c.is_whitespace() {
			i += 1;
			continue;
		}

		if c == '/' && i + 1 < Chars.len() && Chars[i + 1] == '/' {
			i += 2;
			while i < Chars.len() && Chars[i] != '\n' {
				i += 1;
			}
			continue;
		}

		if c == '/' && i + 1 < Chars.len() && Chars[i + 1] == '*' {
			i += 2;
			let mut Depth = 1usize;
			while i < Chars.len() && Depth > 0 {
				if Chars[i] == '\n' {
					Line += 1;
				}
				if Chars[i] == '/' && i + 1 < Chars.len() && Chars[i + 1] == '*'
				{
					Depth += 1;
					i += 2;
					continue;
				}
				if Chars[i] == '*' && i + 1 < Chars.len() && Chars[i + 1] == '/'
				{
					Depth -= 1;
					i += 2;
					continue;
				}
				i += 1;
			}
			continue;
		}

		// Raw string: r"..." / r#"..."#.
		if c == 'r'
			&& i + 1 < Chars.len()
			&& (Chars[i + 1] == '"' || Chars[i + 1] == '#')
		{
			let mut j = i + 1;
			let mut Hashes = 0usize;
			while j < Chars.len() && Chars[j] == '#' {
				Hashes += 1;
				j += 1;
			}
			if j < Chars.len() && Chars[j] == '"' {
				j += 1;
				let Start_Line = Line;
				let mut Text = String::new();
				while j < Chars.len() {
					if Chars[j] == '"' {
						let mut k = j + 1;
						let mut Count = 0usize;
						while k < Chars.len()
							&& Chars[k] == '#'
							&& Count < Hashes
						{
							Count += 1;
							k += 1;
						}
						if Count == Hashes {
							j = k;
							break;
						}
					}
					if Chars[j] == '\n' {
						Line += 1;
					}
					Text.push(Chars[j]);
					j += 1;
				}
				Tokens.push(Token { Kind:Kind::Str, Line:Start_Line, Text });
				i = j;
				continue;
			}
		}

		// Byte string: b"...".
		if c == 'b' && i + 1 < Chars.len() && Chars[i + 1] == '"' {
			i += 1;
			continue;
		}

		if c == '"' {
			let Start_Line = Line;
			let mut Text = String::new();
			i += 1;
			while i < Chars.len() {
				let d = Chars[i];
				if d == '\\' && i + 1 < Chars.len() {
					if Chars[i + 1] == '\n' {
						Line += 1;
					}
					Text.push(d);
					Text.push(Chars[i + 1]);
					i += 2;
					continue;
				}
				if d == '"' {
					i += 1;
					break;
				}
				if d == '\n' {
					Line += 1;
				}
				Text.push(d);
				i += 1;
			}
			Tokens.push(Token { Kind:Kind::Str, Line:Start_Line, Text });
			continue;
		}

		if c == '\'' {
			let mut Is_Char = false;
			if i + 2 < Chars.len()
				&& Chars[i + 1] != '\\'
				&& Chars[i + 2] == '\''
			{
				Is_Char = true;
			} else if i + 1 < Chars.len() && Chars[i + 1] == '\\' {
				let mut j = i + 2;
				while j < Chars.len() && j < i + 10 {
					if Chars[j] == '\'' {
						Is_Char = true;
						break;
					}
					j += 1;
				}
			}
			if Is_Char {
				i += 1;
				while i < Chars.len() {
					if Chars[i] == '\\' && i + 1 < Chars.len() {
						i += 2;
						continue;
					}
					if Chars[i] == '\'' {
						i += 1;
						break;
					}
					if Chars[i] == '\n' {
						Line += 1;
					}
					i += 1;
				}
				Tokens.push(Token {
					Kind:Kind::Other,
					Line,
					Text:"'".to_string(),
				});
				continue;
			}
			Tokens.push(Token { Kind:Kind::Punct, Line, Text:"'".to_string() });
			i += 1;
			continue;
		}

		if c.is_alphabetic() || c == '_' {
			let mut Text = String::new();
			while i < Chars.len()
				&& (Chars[i].is_alphanumeric() || Chars[i] == '_')
			{
				Text.push(Chars[i]);
				i += 1;
			}
			Tokens.push(Token { Kind:Kind::Ident, Line, Text });
			continue;
		}

		if c.is_ascii_digit() {
			let mut Text = String::new();
			while i < Chars.len()
				&& (Chars[i].is_alphanumeric()
					|| Chars[i] == '_'
					|| Chars[i] == '.')
			{
				Text.push(Chars[i]);
				i += 1;
			}
			Tokens.push(Token { Kind:Kind::Other, Line, Text });
			continue;
		}

		Tokens.push(Token { Kind:Kind::Punct, Line, Text:c.to_string() });
		i += 1;
	}

	Tokens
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
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;
