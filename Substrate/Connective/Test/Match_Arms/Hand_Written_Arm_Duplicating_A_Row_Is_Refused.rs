//! # Connective::Test::Match_Arms::Hand_Written_Arm_Duplicating_A_Row_Is_Refused

#[test]
fn Hand_Written_Arm_Duplicating_A_Row_Is_Refused() {
	let Duplicates = Check_Source(
		r#"
fn Route(k: &str) -> i32 {
    Compositional::Lookup! {
        Match: k,
        Rows: { "x" => 1, "y" => 2 },
        Fallback: 0,
    }
}

fn Hand(k: &str) -> i32 {
    match k {
        "x" => 1,
        "z" | "y" => 3,
        _ => 0,
    }
}
"#,
	);

	assert_eq!(
		Duplicates.len(),
		2,
		"expected two duplicates, got {:?}",
		Duplicates
	);

	assert!(Duplicates.iter().any(|d| d.Literal == "x"));

	assert!(Duplicates.iter().any(|d| d.Literal == "y"));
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
