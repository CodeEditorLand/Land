//! # Constructive::Test::CfgGate::Support::Declarations: The `(ID, Feature)` pairs declared in `Capability.rs`.

pub fn Fn(Text:&str) -> Vec<(String, String)> {

	let mut Out = Vec::new();

	let mut Pending:Option<String> = None;

	for Line in Text.lines() {
		let Code = Strip_Comment(Line);

		if let Some(ID) = Quoted_After(Code, "ID:String::from(\"") {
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
		LandRoot::Fn as Land_Root,
		ProductFiles::Fn as Product_Files,
		QuotedAfter::Fn as Quoted_After,
		RailPaths::Fn as Rail_Paths,
		Relative::Fn as Relative,
		StripComment::Fn as Strip_Comment,
	},
};
