//! # Constructive::Test::CfgGate::Support::RailPaths: Every `(file, capability, line)` named by a `Rail::when/unless`
//!
//! attribute in the product source.

pub fn Fn(Root:&Path, Files:&[PathBuf]) -> Vec<(String, String, usize)> {

	let mut Out = Vec::new();

	for Path in Files {
		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		let Rel = Relative(Root, Path);

		for (Index, Line) in Text.lines().enumerate() {
			let Code = Strip_Comment(Line);

			for Marker in
				["#[Rail::when(\"Capability/", "#[Rail::unless(\"Capability/"]
			{
				let mut Rest = Code;

				while let Some(Pos) = Rest.find(Marker) {
					let After = &Rest[Pos + Marker.len()..];

					let Some(End) = After.find('"') else {
						break;
					};

					Out.push((
						Rel.clone(),

						After[..End].to_string(),

						Index + 1,
					));

					Rest = &After[End..];
				}
			}
		}
	}

	Out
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
		Relative::Fn as Relative,
		StripComment::Fn as Strip_Comment,
	},
};
