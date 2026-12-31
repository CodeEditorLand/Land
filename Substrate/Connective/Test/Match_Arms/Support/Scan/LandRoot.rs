//! # Connective::Test::Match_Arms::Support::LandRoot

pub fn Fn() -> PathBuf {
	let Manifest = Path::new(env!("CARGO_MANIFEST_DIR"));

	Manifest
		.join("../..")
		.canonicalize()
		.unwrap_or_else(|_| Manifest.join("../.."))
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
	Scan::{Tokenize::Fn as Tokenize, WalkRustFiles::Fn as Walk_Rust_Files},
};
