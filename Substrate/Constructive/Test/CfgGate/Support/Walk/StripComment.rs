//! # Constructive::Test::CfgGate::Support::StripComment: Strip a `//` line comment while leaving string and character literals
//!
//! intact enough to find comment markers. Doc comments (`///`, `//!`) are
//! comments too, so examples in docs do not trip the gate.

pub fn Fn(Line:&str) -> &str {
	let Bytes = Line.as_bytes();

	let mut Index = 0;

	let mut In_Quote:Option<u8> = None;

	while Index < Bytes.len() {
		let Each = Bytes[Index];

		if let Some(Quote) = In_Quote {
			if Each == b'\\' {
				Index += 2;

				continue;
			}

			if Each == Quote {
				In_Quote = None;
			}

			Index += 1;

			continue;
		}

		if Each == b'"' || Each == b'\'' {
			In_Quote = Some(Each);

			Index += 1;

			continue;
		}

		if Each == b'/' && Index + 1 < Bytes.len() && Bytes[Index + 1] == b'/' {
			return &Line[..Index];
		}

		Index += 1;
	}

	Line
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
use crate::Support::Walk::Relative::Fn as Relative;
use crate::Support::Walk::QuotedAfter::Fn as Quoted_After;
use crate::Support::Walk::Declarations::Fn as Declarations;
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;
