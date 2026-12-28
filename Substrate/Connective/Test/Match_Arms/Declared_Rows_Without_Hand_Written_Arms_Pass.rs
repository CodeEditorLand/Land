//! # Connective::Test::Match_Arms::Declared_Rows_Without_Hand_Written_Arms_Pass

#[test]
fn Declared_Rows_Without_Hand_Written_Arms_Pass() {

	assert!(
		Check_Source(
			r#"
fn Route(k: &str) -> i32 {
    Compositional::Trigger! {
        Match: k,
        Rows: { "x" => 1, "y" if k.len() > 1 => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "z" => 1,
        _ => 0,
    }
}
"#
		)
		.is_empty()
	);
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
		MatchingClose::Fn as Matching_Close,
		SplitTopLevel::Fn as Split_Top_Level,
	},
	Contract::{
		Allowlisted::Const as Allowlisted,
		Duplicate::Struct as Duplicate,
		Kind::Enum as Kind,
		Token::Struct as Token,
	},
	Scan::{
		LandRoot::Fn as Land_Root,
		Tokenize::Fn as Tokenize,
		WalkRustFiles::Fn as Walk_Rust_Files,
	},
};
