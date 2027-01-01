//! # Constructive::Test::CfgGate::Support::QuotedAfter: The quoted value following `Marker` in `Text`.

pub fn Fn(Text: &str, Marker: &str) -> Option<String> {
	let Start = Text.find(Marker)? + Marker.len();

	let Rest = &Text[Start..];

	let End = Rest.find('"')?;

	Some(Rest[..End].to_string())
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
		RailPaths::Fn as Rail_Paths,
		Relative::Fn as Relative,
		StripComment::Fn as Strip_Comment,
	},
};
