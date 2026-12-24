//! # Constructive::Test::CfgGate::Support::AllProductFiles: All product source files under the Land root.

pub fn Fn() -> (PathBuf, Vec<PathBuf>) {
	let Root = Land_Root();

	let mut Files = Vec::new();

	Product_Files(&Root, &mut Files);

	Files.sort();

	(Root, Files)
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
use crate::Support::Walk::StripComment::Fn as Strip_Comment;
use crate::Support::Walk::Relative::Fn as Relative;
use crate::Support::Walk::QuotedAfter::Fn as Quoted_After;
use crate::Support::Walk::Declarations::Fn as Declarations;
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;
