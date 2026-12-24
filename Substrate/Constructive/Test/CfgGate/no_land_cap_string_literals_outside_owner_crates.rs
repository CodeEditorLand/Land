//! # Constructive::Test::CfgGate::no_land_cap_string_literals_outside_owner_crates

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
use crate::Support::Walk::ProductFiles::Fn as Product_Files;
use crate::Support::Walk::AllProductFiles::Fn as All_Product_Files;
use crate::Support::Walk::StripComment::Fn as Strip_Comment;
use crate::Support::Walk::Relative::Fn as Relative;
use crate::Support::Walk::QuotedAfter::Fn as Quoted_After;
use crate::Support::Walk::Declarations::Fn as Declarations;
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;

#[test]
fn no_land_cap_string_literals_outside_owner_crates() {
	let (Root, Files) = All_Product_Files();

	let mut Bad:Vec<String> = Vec::new();

	for Path in &Files {
		let Rel = Relative(&Root, Path);

		if Rel.starts_with("Substrate/Compositional/")
			|| Rel.starts_with("Substrate/Rail/")
		{
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		for (Index, Line) in Text.lines().enumerate() {
			if Strip_Comment(Line).contains("land_cap_") {
				Bad.push(format!("{Rel}:{}: {}", Index + 1, Line.trim()));
			}
		}
	}

	assert!(
		Bad.is_empty(),
		"`land_cap_` appears in code outside Substrate/Compositional and \
		 Substrate/Rail: {Bad:#?}"
	);
}
