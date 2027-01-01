//! # Constructive::Test::CfgGate::Support::StripComment: Strip a `//` line comment while leaving string and character literals
//!
//! intact enough to find comment markers. Doc comments (`///`, `//!`) are
//! comments too, so examples in docs do not trip the gate.

pub fn Fn(Line: &str) -> &str {
	let Bytes = Line.as_bytes();

	let mut Index = 0;

	let mut In_Quote: Option<u8> = None;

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
	},
};
