//! # Connective::Test::Match_Arms::Support::Allowlisted: Legitimate duplicates, allowed explicitly with a reason.

pub const Const:&[(&str, &str)] = &[
	// The inner event-name match inside this Trigger! row's RHS maps the
	// same four tree-event literals to `$treeView:*` names; the outer row
	// declares the route and the inner match is a value map, not a second
	// route declaration.
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:selectionChanged",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:collapseElement",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:expandElement",
	),
	(
		"Element/Mountain/Configuration/Source/IPC/WindServiceHandlers/\
		 DispatchMatch.rs",
		"tree:visibilityChanged",
	),
	// `State` declares `Failed => "failed"`; the hand-written `Outcome::Parse`
	// arm maps the same lowercase literal for a different enum.
	("Substrate/Operational/Source/Activation.rs", "failed"),
];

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
