//! # Constructive::Test::CfgGate: the capability cfg surface has one owner
//!
//! ## Contract
//!
//! - Product source MUST NOT contain a raw `#[cfg(...land_cap_...)]` attribute
//!   site; any such site fails `no_raw_land_cap_cfg_attributes` (mechanism:
//!   `assert!` over the collected list).
//! - The `land_cap_` literal MUST NOT appear in code outside
//!   `Substrate/Compositional` and `Substrate/Rail`;
//!   `no_land_cap_string_literals_outside_owner_crates` MUST fail otherwise
//!   (mechanism: `assert!`).
//! - `Substrate/Store/Source/Capability.rs` MUST declare `Window`,
//!   `CommandRelay` and `DocumentService`.
//! - Every `#[Rail::when("Capability/<Name>")]` and
//!   `#[Rail::unless("Capability/<Name>")]` MUST name a declared capability,
//!   and `Capability_Flag(<Name>)` MUST equal `Capability_Name(<Feature>)` for
//!   that declaration (mechanism: `assert!`).
//! - The file walker MUST skip `Target`, `Documentation`, `Dependency`,
//!   `node_modules`, `.git`, `Generated`, every `Test/` directory and every
//!   `Test*.rs` file, and MUST ignore `//` comments.
//!
//! ## Limits
//!
//! - Parsing is line-based and heuristic: it strips `//` comments but not block
//!   comments, and matches `#[cfg` up to the next `]`.
//! - Only the three authored capability declarations are required; the gate
//!   does not verify other capability rows beyond those names.
//! - It depends on the surrounding Land tree being present under
//!   `CARGO_MANIFEST_DIR`.
//!
//! Because: capability gates must stay a closed set derived from authored
//! capability rows instead of hand-spelled cfg strings.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

use std::path::{Path, PathBuf};

use Compositional::Cfg;

/// Directories never treated as product source.
const Skip_Dirs:&[&str] = &[
	"Target",
	"Documentation",
	"Dependency",
	"node_modules",
	".git",
	"Generated",
];

/// The authored capability declarations the Rail paths must match.
const Declarations_Path:&str = "Substrate/Store/Source/Capability.rs";

/// The capability declarations that must exist (the authored rows).
const Expected_Declarations:&[&str] =
	&["Window", "CommandRelay", "DocumentService"];

/// The Land root: the first ancestor of `CARGO_MANIFEST_DIR` holding
/// `.env.Land` or `.env.Land.Sample`, falling back to `../..`.
fn Land_Root() -> PathBuf {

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

/// Collect every product `.rs` file under `Dir`, skipping the excluded
/// directories and every `Test/` directory or `Test*.rs` file.
fn Product_Files(Dir:&Path, Out:&mut Vec<PathBuf>) {

	let Ok(Entries) = std::fs::read_dir(Dir) else {
		return;
	};

	for Entry in Entries.flatten() {
		let Path = Entry.path();

		let Name = Entry.file_name().to_string_lossy().to_string();

		let Is_Dir =
			Entry.file_type().map(|Each| Each.is_dir()).unwrap_or(false);

		if Is_Dir {
			if Skip_Dirs.contains(&Name.as_str()) || Name == "Test" {
				continue;
			}

			Product_Files(&Path, Out);

			continue;
		}

		if !Name.ends_with(".rs") || Name.starts_with("Test") {
			continue;
		}

		Out.push(Path);
	}
}

/// All product source files under the Land root.
fn All_Product_Files() -> (PathBuf, Vec<PathBuf>) {

	let Root = Land_Root();

	let mut Files = Vec::new();

	Product_Files(&Root, &mut Files);

	Files.sort();

	(Root, Files)
}

/// Strip a `//` line comment while leaving string and character literals
/// intact enough to find comment markers. Doc comments (`///`, `//!`) are
/// comments too, so examples in docs do not trip the gate.
fn Strip_Comment(Line:&str) -> &str {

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

/// Relative path from the Land root, using `/` separators for stable checks.
fn Relative(Root:&Path, Path:&Path) -> String {

	Path.strip_prefix(Root).unwrap_or(Path).to_string_lossy().replace('\\', "/")
}

/// The quoted value following `Marker` in `Text`.
fn Quoted_After(Text:&str, Marker:&str) -> Option<String> {

	let Start = Text.find(Marker)? + Marker.len();

	let Rest = &Text[Start..];

	let End = Rest.find('"')?;

	Some(Rest[..End].to_string())
}

/// The `(Id, Feature)` pairs declared in `Capability.rs`.
fn Declarations(Text:&str) -> Vec<(String, String)> {

	let mut Out = Vec::new();

	let mut Pending:Option<String> = None;

	for Line in Text.lines() {
		let Code = Strip_Comment(Line);

		if let Some(Id) = Quoted_After(Code, "Id:String::from(\"") {
			Pending = Some(Id);
		}

		if let Some(Rest) = Code.trim().strip_prefix("Feature:") {
			let Some(Id) = Pending.clone() else {
				continue;
			};

			let Feature =
				if let Some(Value) = Quoted_After(Rest, "String::from(\"") {
					Some(Value)
				} else if let Some(Value) =
					Quoted_After(Rest, "Capability_Feature(\"")

				{
					Some(Cfg::Capability_Feature(&Value))
				} else {
					None
				};

			if let Some(Feature) = Feature {
				Out.push((Id, Feature));

				Pending = None;
			}
		}
	}

	Out
}

/// Every `(file, capability, line)` named by a `Rail::when/unless`
/// attribute in the product source.
fn Rail_Paths(Root:&Path, Files:&[PathBuf]) -> Vec<(String, String, usize)> {

	let mut Out = Vec::new();

	for Path in Files {
		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		let Rel = Relative(Root, Path);

		for (Index, Line) in Text.lines().enumerate() {
			let Code = Strip_Comment(Line);

			for Marker in
				["#[Rail::when(\"Capability/", "#[Rail::unless(\"Capability/"]
			{
				let mut Rest = Code;

				while let Some(Pos) = Rest.find(Marker) {
					let After = &Rest[Pos + Marker.len()..];

					let Some(End) = After.find('"') else {
						break;
					};

					Out.push((
						Rel.clone(),

						After[..End].to_string(),

						Index + 1,
					));

					Rest = &After[End..];
				}
			}
		}
	}

	Out
}

#[test]
fn no_raw_land_cap_cfg_attributes() {

	let (Root, Files) = All_Product_Files();

	let mut Bad:Vec<String> = Vec::new();

	for Path in &Files {
		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		let Code:String =
			Text.lines().map(Strip_Comment).collect::<Vec<_>>().join("\n");

		let Rel = Relative(&Root, Path);

		for (At, _) in Code.match_indices("#[cfg") {
			let Rest = &Code[At..];

			let End = Rest.find(']').unwrap_or(Rest.len());

			let Attribute = &Rest[..End];

			if Attribute.contains("land_cap_") {
				let Line = Code[..At].matches('\n').count() + 1;

				Bad.push(format!(
					"{Rel}:{Line}: {}",

					Attribute.replace('\n', " ")
				));
			}
		}
	}

	assert!(
		Bad.is_empty(),

		"raw #[cfg(...land_cap_...)] attribute sites in product source: \
		 {Bad:#?}"
	);
}

#[test]
fn no_land_cap_string_literals_outside_owner_crates() {

	let (Root, Files) = All_Product_Files();

	let mut Bad:Vec<String> = Vec::new();

	for Path in &Files {
		let Rel = Relative(&Root, Path);

		if Rel.starts_with("Substrate/Compositional/")

			|| Rel.starts_with("Substrate/Rail/")

		{
			continue;
		}

		let Ok(Text) = std::fs::read_to_string(Path) else {
			continue;
		};

		for (Index, Line) in Text.lines().enumerate() {
			let Code = Strip_Comment(Line);

			if Code.contains("land_cap_") {
				Bad.push(format!("{Rel}:{}: {}", Index + 1, Line.trim()));
			}
		}
	}

	assert!(
		Bad.is_empty(),

		"`land_cap_` appears in code outside Substrate/Compositional and \
		 Substrate/Rail: {Bad:#?}"
	);
}

#[test]
fn land_rail_capabilities_match_declarations() {

	let (Root, Files) = All_Product_Files();

	let Declarations_Text =
		std::fs::read_to_string(Root.join(Declarations_Path))
			.unwrap_or_default();

	let Declared = Declarations(&Declarations_Text);

	let mut Mut_Missing:Vec<String> = Vec::new();

	for Name in Expected_Declarations {
		if !Declared.iter().any(|(Id, _)| Id == Name) {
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
		let Some((_, Feature)) = Declared.iter().find(|(Id, _)| Id == &Name)

		else {
			Bad.push(format!(
				"{File}:{Line}: Capability/{Name} is not declared in \
				 {Declarations_Path}"
			));

			continue;
		};

		let From_Path = Cfg::Capability_Flag(&Name);

		let From_Declaration = Cfg::Capability_Name(Feature);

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
