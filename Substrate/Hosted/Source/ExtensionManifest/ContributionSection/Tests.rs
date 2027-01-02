//! # Hosted::ExtensionManifest::ContributionSection::Tests: order, label and classification controls for the one contributes-section table

use super::Enum;

/// Whether keys are unique and strictly ascending by their lower-cased spelling.
fn Sorted_By_Key(Keys: &[&str]) -> bool {
	for Pair in Keys.windows(2) {
		if Pair[0].to_ascii_lowercase() >= Pair[1].to_ascii_lowercase() {
			return false;
		}
	}

	true
}

#[test]
fn Declares_Every_Section_Once_In_Key_Order() {
	let Keys: Vec<&str> = Enum::All.iter().map(|Each| Each.Key()).collect();

	assert_eq!(Keys.len(), 57, "the closed set names 57 contributes keys");

	assert_eq!(Enum::All.len(), Keys.len(), "All lists every key once");

	assert!(
		Sorted_By_Key(&Keys),
		"every key is unique and All is sorted by the lower-cased key"
	);

	assert!(
		!Sorted_By_Key(&["chatAgents", "chatAgents"]),
		"a repeated key is refused"
	);

	assert!(
		!Sorted_By_Key(&["commands", "chatAgents"]),
		"an out-of-order key is refused"
	);

	assert!(
		!Sorted_By_Key(&["chatAgents", "chatAgents", "chatSkills"]),
		"a repeated key between ordered keys is refused"
	);
}

#[test]
fn Classifies_Every_Key_And_Refuses_Unknown_Or_Wrong_Case_Keys() {
	for Class in Enum::All {
		let Key = Class.Key();

		assert!(!Key.is_empty(), "every section has a contributes key");

		assert_eq!(
			Enum::From_Key(Key),
			Some(*Class),
			"From_Key classifies `{Key}` back to its variant"
		);
	}

	assert_eq!(
		Enum::From_Key("notAContributedSection"),
		None,
		"an unknown contributes key is refused"
	);

	assert_eq!(
		Enum::From_Key("Commands"),
		None,
		"the key match is exact and case-sensitive"
	);

	assert_eq!(Enum::From_Key(""), None, "an empty key is refused");
}

#[test]
fn Routes_Typed_Sections_And_Stocks_The_Rest() {
	let Typed = [
		"commands",
		"menus",
		"keybindings",
		"configuration",
		"configurationDefaults",
		"views",
		"viewsContainers",
		"languages",
		"grammars",
		"themes",
		"iconThemes",
		"productIconThemes",
	];

	let mut Typed_Seen = 0usize;

	for Class in Enum::All {
		let Key = Class.Key();

		let Is_Typed = Typed.contains(&Key);

		let Expected = match Is_Typed {
			true => {
				crate::ExtensionManifest::ContributionSectionRoute::Enum::Typed
			},

			false => {
				crate::ExtensionManifest::ContributionSectionRoute::Enum::Stock
			},
		};

		assert_eq!(
			Class.Route(),
			Expected,
			"the route of `{Key}` matches its declared typed-row family"
		);

		if Is_Typed {
			Typed_Seen += 1;
		}
	}

	assert_eq!(
		Typed_Seen,
		Typed.len(),
		"every typed row family is classified"
	);
}
