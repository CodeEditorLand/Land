//! # Constructive::Test::CfgGate::no_raw_land_cap_cfg_attributes

#[test]
fn no_raw_land_cap_cfg_attributes() {
	let (Root, Files) = All_Product_Files();

	let mut Bad:Vec<String> = Vec::new();

	for Path in &Files {
		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		let Code:String =
			Text.lines().map(Strip_Comment).collect::<Vec<_>>().join("\n");

		let Rel = Relative(&Root, Path);

		for (At, _) in Code.match_indices("#[cfg") {
			let Rest = &Code[At..];

			let End = Rest.find(']').unwrap_or(Rest.len());

			let Attribute = &Rest[..End];

			if Attribute.contains("land_cap_") {
				let Line = Code[..At].matches('\n').count() + 1;

				Bad.push(format!(
					"{Rel}:{Line}: {}",
					Attribute.replace('\n', " ")
				));
			}
		}
	}

	assert!(
		Bad.is_empty(),
		"raw #[cfg(...land_cap_...)] attribute sites in product source: \
		 {Bad:#?}"
	);
}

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
