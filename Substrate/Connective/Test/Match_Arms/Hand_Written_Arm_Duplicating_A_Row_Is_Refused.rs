//! # Connective::Test::Match_Arms::Hand_Written_Arm_Duplicating_A_Row_Is_Refused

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
use crate::Support::Scan::Tokenize::Fn as Tokenize;
use crate::Support::Scan::WalkRustFiles::Fn as Walk_Rust_Files;
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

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
