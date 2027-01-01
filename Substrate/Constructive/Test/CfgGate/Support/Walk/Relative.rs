//! # Constructive::Test::CfgGate::Support::Relative: Relative path from the Land root, using `/` separators for stable checks.

pub fn Fn(Root: &Path, Path: &Path) -> String {
	Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy().replace('\\', "/")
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
		StripComment::Fn as Strip_Comment,
	},
};
