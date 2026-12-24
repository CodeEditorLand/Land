//! # Connective::Test::Match_Arms::Support::WalkRustFiles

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
use crate::Support::Scan::LandRoot::Fn as Land_Root;
use crate::Support::Contract::Allowlisted::Const as Allowlisted;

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
			Walk_Rust_Files(&Path, Out);
		} else if Path.extension().and_then(|e| e.to_str()) == Some("rs") {
			Out.push(Path);
		}
	}
}
