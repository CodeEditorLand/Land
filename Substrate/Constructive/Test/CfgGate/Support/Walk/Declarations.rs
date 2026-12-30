//! # Constructive::Test::CfgGate::Support::Declarations: The `(ID, Feature)` pairs declared in `Defaults_Decl.rs`.

pub fn Fn(Text:&str) -> Vec<(String, String)> {

	let mut Out = Vec::new();

	let mut Pending:Option<String> = None;

	let mut Pending_Feature:Option<String> = None;

	for Line in Text.lines() {
		let Code = Strip_Comment(Line);

		if let Some(ID) = Pending_Feature.take() {
			if let Some(Value) = Quoted_After(Code, "\"") {
				Out.push((ID, Capability_Feature(&Value)));
			} else {
				Pending_Feature = Some(ID);
			}

			continue;
		}

		if let Some(ID) = Quoted_After(Code, "ID:String::from(\"") {
			Pending = Some(ID);
		}

		let Some(Rest) = Code.trim().strip_prefix("Feature:") else {
			continue;
		};

		let Some(ID) = Pending.clone() else {
			continue;
		};

		if let Some(Value) = Quoted_After(Rest, "String::from(\"") {
			Out.push((ID, Value));

			Pending = None;
		} else if let Some(Value) =
			Quoted_After(Rest, "Capability_Feature::Fn(\"")

		{
			Out.push((ID, Capability_Feature(&Value)));

			Pending = None;
		} else if let Some(Value) = Quoted_After(Rest, "Capability_Feature(\"")

		{
			Out.push((ID, Capability_Feature(&Value)));

			Pending = None;
		} else if Rest.contains("Capability_Feature::Fn(") {
			Pending_Feature = Some(ID);

			Pending = None;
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
