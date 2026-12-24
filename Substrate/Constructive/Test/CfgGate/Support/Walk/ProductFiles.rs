//! # Constructive::Test::CfgGate::Support::ProductFiles: Collect every product `.rs` file under `Dir`, skipping the excluded
//!
//! directories and every `Test/` directory or `Test*.rs` file.

use std::path::{Path, PathBuf};
use Compositional::Cfg::Capability::{
	Capability_Feature::Fn as Capability_Feature,
	Capability_Flag::Fn as Capability_Flag,
	Capability_Name::Fn as Capability_Name,
};

use crate::Support::Source::SkipDirs::Const as Skip_Dirs;
use crate::Support::Source::DeclarationsPath::Const as Declarations_Path;
use crate::Support::Source::ExpectedDeclarations::Const as Expected_Declarations;
use crate::Support::Walk::LandRoot::Fn as Land_Root;
use crate::Support::Walk::AllProductFiles::Fn as All_Product_Files;
use crate::Support::Walk::StripComment::Fn as Strip_Comment;
use crate::Support::Walk::Relative::Fn as Relative;
use crate::Support::Walk::QuotedAfter::Fn as Quoted_After;
use crate::Support::Walk::Declarations::Fn as Declarations;
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;

pub fn Fn(Dir:&Path, Out:&mut Vec<PathBuf>) {
	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		if Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false) {
			if Skip_Dirs.contains(&Name.as_str()) || Name == "Test" {
				continue;
			}

			Product_Files(&Path, Out);

			continue;
		}

		if !Name.ends_with(".rs") || Name.starts_with("Test") {
			continue;
		}

		Out.push(Path);
	}
}
