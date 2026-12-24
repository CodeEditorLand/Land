//! # Connective::Test::Match_Arms::Support::CollectHandWrittenArms: Hand-written string-literal patterns: `"lit" =>` or `"a" | "b" =>`, not
//!
//! inside a row table's pattern.

use std::path::{Path, PathBuf};
use bbtree::unsync::BBTreeMap;

use crate::Support::Contract::Kind::Enum as Kind;
use crate::Support::Contract::Token::Struct as Token;
use crate::Support::Contract::Duplicate::Struct as Duplicate;
use crate::Support::Check::CheckSource::Fn as Check_Source;
use crate::Support::Check::CollectTables::Fn as Collect_Tables;
use crate::Support::Check::CollectRows::Fn as Collect_Rows;
use crate::Support::Check::AtArrow::Fn as At_Arrow;
use crate::Support::Check::FindTopLevel::Fn as Find_Top_Level;
use crate::Support::Check::SplitTopLevel::Fn as Split_Top_Level;
use crate::Support::Check::MatchingClose::Fn as Matching_Close;
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

pub fn Fn(
	Tokens:&[Token],
	Marked:&[bool],
) -> Vec<(String, usize)> {
	let mut Arms = Vec::new();

	for i in 0..Tokens.len() {
		if Tokens[i].Kind != Kind::Str || Marked[i] {
			continue;
		}

		if !(if i == 0 {
			false
		} else {
			let Prev = &Tokens[i - 1];
			Prev.Kind == Kind::Punct
				&& matches!(Prev.Text.as_str(), "{" | "," | "}")
		}) {
			continue;
		}

		let mut Lits = vec![i];
		let mut j = i + 1;
		while j + 1 < Tokens.len()
			&& Tokens[j].Kind == Kind::Punct
			&& Tokens[j].Text == "|"
			&& Tokens[j + 1].Kind == Kind::Str
		{
			Lits.push(j + 1);
			j += 2;
		}

		if !At_Arrow(Tokens, j) {
			continue;
		}

		for Lit in Lits {
			Arms.push((Tokens[Lit].Text.clone(), Tokens[Lit].Line));
		}
	}

	Arms
}
