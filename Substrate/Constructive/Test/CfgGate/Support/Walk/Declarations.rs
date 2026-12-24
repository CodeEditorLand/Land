//! # Constructive::Test::CfgGate::Support::Declarations: The `(ID, Feature)` pairs declared in `Capability.rs`.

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
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;

pub fn Fn(Text:&str) -> Vec<(String, String)> {
	let mut Out = Vec::new();

	let mut Pending:Option<String> = None;

	for Line in Text.lines() {
		let Code = Strip_Comment(Line);

		if let Some(ID) = Quoted_After(Code, "Id:String::from(\"") {
			Pending = Some(ID);
		}

		if let Some(Rest) = Code.trim().strip_prefix("Feature:") {
			let Some(ID) = Pending.clone() else {
				continue;
			};

			let Feature =
				if let Some(Value) = Quoted_After(Rest, "String::from(\"") {
					Some(Value)
				} else if let Some(Value) =
					Quoted_After(Rest, "Capability_Feature(\"")
				{
				Some(Capability_Feature(&Value))
				} else {
					None
				};

			if let Some(Feature) = Feature {
				Out.push((ID, Feature));

				Pending = None;
			}
		}
	}

	Out
}
