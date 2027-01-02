//! # Hosted::ExtensionManifest::Test::Derive_And_Validate_Typed_Section_Entries_For_Every_Classified_Section: typed section entries for every classified section

#[test]
fn Fn() {
	let Parsed = Parse(
		"acme.sample",
		&json!({
			"contributes": {
				"authentication": [{"id": "auth.a"}],
				"commands": [{"command": "test.cmd"}],
				"menus": {"commandPalette": [{"command": "test.cmd", "when": "true"}]},
				"problemMatchers": [{"name": "matcher.one", "owner": "one"}],
				"snippets": [{"language": "rust", "path": "./snippets/rust.json"}],
				"terminal": {"profiles": [{"id": "profile.a"}]},
				"views": {"explorer": [{"id": "view.a", "name": "View A"}]}
			},
			"name": "sample",
			"publisher": "acme"
		}),
	);

	for Row in &Parsed.Sections {
		let Class = ContributionSection::From_Key(&Row.Name)
			.expect("classified section");

		let Rows = Parsed
			.SectionEntries
			.iter()
			.filter(|Each| Each.Section == Row.Name)
			.count();

		assert_eq!(Rows, Row.Count, "section {} row count", Row.Name);

		let _ = Class.Route();
	}

	assert!(
		Validate_Sections(
			&Parsed.ID,
			&Parsed.Sections,
			&Parsed.SectionEntries
		)
		.is_ok()
	);

	let Matcher = Parsed
		.SectionEntries
		.iter()
		.find(|Each| Each.Section == "problemMatchers")
		.expect("problem matcher entry");

	assert_eq!(Matcher.ID, "matcher.one");

	let Command = Parsed
		.SectionEntries
		.iter()
		.find(|Each| Each.Section == "commands")
		.expect("command entry");

	assert_eq!(Command.ID, "test.cmd");

	let Group = Parsed
		.SectionEntries
		.iter()
		.find(|Each| Each.Section == "menus")
		.expect("menu group entry");

	assert_eq!(Group.Group, "commandPalette");

	let Unknown =
		vec![SectionRow { Count: 1, Name: String::from("unknownSection") }];

	assert!(Validate_Sections("acme.sample", &Unknown, &[]).is_err());

	let Missing =
		vec![SectionRow { Count: 2, Name: String::from("snippets") }];

	assert!(
		Validate_Sections("acme.sample", &Missing, &Parsed.SectionEntries)
			.is_err()
	);
}

use serde_json::json;

use crate::ExtensionManifest::ContributionSection::Enum as ContributionSection;
use crate::ExtensionManifest::Parse::Fn as Parse;
use crate::ExtensionManifest::Row::SectionRow::Struct as SectionRow;
use crate::ExtensionManifest::Section::Validate_Sections::Fn as Validate_Sections;
