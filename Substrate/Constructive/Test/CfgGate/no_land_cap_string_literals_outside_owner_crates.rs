//! # Constructive::Test::CfgGate::no_land_cap_string_literals_outside_owner_crates: no land cap string literals outside owner crates

#[test]
fn no_land_cap_string_literals_outside_owner_crates() {
	let (Root, Files) = All_Product_Files();

	let mut Bad: Vec<String> = Vec::new();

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

use std::path::{Path, PathBuf};

use Compositional::Cfg::Capability::{
	Capability_Feature::Fn as Capability_Feature,
	Capability_Flag::Fn as Capability_Flag,
	Capability_Name::Fn as Capability_Name,
};

use crate::Support::{
	Source::{
		DeclarationsPath::Const as Declarations_Path,
		ExpectedDeclarations::Const as Expected_Declarations,
		SkipDirs::Const as Skip_Dirs,
	},
	Walk::{
		AllProductFiles::Fn as All_Product_Files,
		Declarations::Fn as Declarations,
		LandRoot::Fn as Land_Root,
		ProductFiles::Fn as Product_Files,
		QuotedAfter::Fn as Quoted_After,
		RailPaths::Fn as Rail_Paths,
		Relative::Fn as Relative,
		StripComment::Fn as Strip_Comment,
	},
};
