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
