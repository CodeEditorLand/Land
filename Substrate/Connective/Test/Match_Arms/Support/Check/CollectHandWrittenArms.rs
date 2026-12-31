//! # Connective::Test::Match_Arms::Support::CollectHandWrittenArms: Hand-written string-literal patterns: `"lit" =>` or `"a" | "b" =>`, not
//!
//! inside a row table's pattern.

pub fn Fn(Tokens:&[Token], Marked:&[bool]) -> Vec<(String, usize)> {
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

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::Support::{
	Check::{
		AtArrow::Fn as At_Arrow,
		CheckSource::Fn as Check_Source,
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
