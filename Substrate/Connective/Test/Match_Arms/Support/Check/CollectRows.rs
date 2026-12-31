//! # Connective::Test::Match_Arms::Support::CollectRows

pub fn Fn(
	Tokens:&[Token],

	Macro_Name:&str,

	Start:usize,

	End:usize,

	Rows:&mut Vec<(String, usize)>,

	Marked:&mut [bool],
) {
	let Segments = Split_Top_Level(Tokens, Start, End, ",");

	for (Seg_Start, Seg_End) in Segments {
		if Seg_Start >= Seg_End {
			continue;
		}

		if Macro_Name == "Keyed" {
			for Token in &Tokens[Seg_Start..Seg_End] {
				if Token.Kind == Kind::Str {
					Rows.push((Token.Text.clone(), Token.Line));
				}
			}

			continue;
		}

		let Some(Arrow) = Find_Top_Level(Tokens, Seg_Start, Seg_End, |t| {
			t.Kind == Kind::Punct && t.Text == "="
		}) else {
			continue;
		};

		// The arrow is two tokens `=` `>`.
		if Arrow + 1 >= Seg_End
			|| Tokens[Arrow + 1].Kind != Kind::Punct
			|| Tokens[Arrow + 1].Text != ">"
		{
			continue;
		}

		let Pattern_End = Find_Top_Level(Tokens, Seg_Start, Arrow, |t| {
			t.Kind == Kind::Ident && t.Text == "if"
		})
		.unwrap_or(Arrow);

		for idx in Seg_Start..Pattern_End {
			if Tokens[idx].Kind == Kind::Str {
				Rows.push((Tokens[idx].Text.clone(), Tokens[idx].Line));
			}
		}

		for Slot in Marked.iter_mut().take((Arrow + 2).min(End)).skip(Seg_Start)
		{
			*Slot = true;
		}
	}
}

use std::path::{Path, PathBuf};

use bbtree::unsync::BBTreeMap;

use crate::Support::{
	Check::{
		AtArrow::Fn as At_Arrow,
		CheckSource::Fn as Check_Source,
		CollectHandWrittenArms::Fn as Collect_Hand_Written_Arms,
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
