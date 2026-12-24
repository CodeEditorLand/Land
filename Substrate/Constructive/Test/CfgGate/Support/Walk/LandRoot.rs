//! # Constructive::Test::CfgGate::Support::LandRoot: The Land root: the first ancestor of `CARGO_MANIFEST_DIR` holding
//!
//! `.env.Land` or `.env.Land.Sample`, falling back to `../..`.

pub fn Fn() -> PathBuf {
	let Manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

	for Base in Manifest.ancestors() {
		if Base.join(".env.Land").is_file()
			|| Base.join(".env.Land.Sample").is_file()
		{
			return Base.to_path_buf();
		}
	}

	Manifest
		.join("../..")
		.canonicalize()
		.unwrap_or_else(|_| Manifest.join("../.."))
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
use crate::Support::Walk::ProductFiles::Fn as Product_Files;
use crate::Support::Walk::AllProductFiles::Fn as All_Product_Files;
use crate::Support::Walk::StripComment::Fn as Strip_Comment;
use crate::Support::Walk::Relative::Fn as Relative;
use crate::Support::Walk::QuotedAfter::Fn as Quoted_After;
use crate::Support::Walk::Declarations::Fn as Declarations;
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;
