//! # Constructive::Test::CfgGate::Support::SkipDirs: Directories never treated as product source.

pub const Const:&[&str] = &[
	"Target",

	"Documentation",

	"Dependency",

	"node_modules",

	".git",

	"Generated",
];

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
