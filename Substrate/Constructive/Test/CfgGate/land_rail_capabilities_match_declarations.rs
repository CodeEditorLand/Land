//! # Constructive::Test::CfgGate::land_rail_capabilities_match_declarations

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
use crate::Support::Walk::Declarations::Fn as Declarations;
use crate::Support::Walk::RailPaths::Fn as Rail_Paths;

#[test]
fn Fn() {
	let (Root, Files) = All_Product_Files();

	let Declarations_Text =
		std::fs::read_to_string(Root.join(Declarations_Path))
			.unwrap_or_default();

	let Declared = Declarations(&Declarations_Text);

	let mut Mut_Missing:Vec<String> = Vec::new();

	for Name in Expected_Declarations {
		if !Declared.iter().any(|(ID, _)| ID == Name) {
			Mut_Missing.push((*Name).to_string());
		}
	}

	assert!(
		Mut_Missing.is_empty(),
		"{Declarations_Path} is missing capability declaration(s): \
		 {Mut_Missing:?}"
	);

	let mut Bad:Vec<String> = Vec::new();

	for (File, Name, Line) in Rail_Paths(&Root, &Files) {
		let Some((_, Feature)) = Declared.iter().find(|(ID, _)| ID == &Name)
		else {
			Bad.push(format!(
				"{File}:{Line}: Capability/{Name} is not declared in \
				 {Declarations_Path}"
			));

			continue;
		};

	let From_Path = Capability_Flag(&Name);

	let From_Declaration = Capability_Name(Feature);

		if From_Path != From_Declaration {
			Bad.push(format!(
				"{File}:{Line}: Capability/{Name} derives {From_Path} but the \
				 declaration feature `{Feature}` derives {From_Declaration}"
			));
		}
	}

	assert!(
		Bad.is_empty(),
		"Rail capability paths do not match the declarations: {Bad:#?}"
	);
}
