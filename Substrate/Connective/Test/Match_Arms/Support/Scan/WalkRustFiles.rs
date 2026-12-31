//! # Connective::Test::Match_Arms::Support::WalkRustFiles

pub fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Path.is_dir() {
			if matches!(
				Name.as_str(),
				"Target"
					| "Dependency"
					| "node_modules"
					| "Documentation"
					| "dist"
					| "build"
			) {
				continue;
			}

			Fn(&Path, Out);
		} else if Path.extension().and_then(|e| e.to_str()) == Some("rs") {
			Out.push(Path);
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
	Scan::{LandRoot::Fn as Land_Root, Tokenize::Fn as Tokenize},
};
