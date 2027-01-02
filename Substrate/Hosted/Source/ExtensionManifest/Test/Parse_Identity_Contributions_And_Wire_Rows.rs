//! # Hosted::ExtensionManifest::Test::Parse_Identity_Contributions_And_Wire_Rows: identity, contributions and wire rows

#[test]
fn Fn() {
	let Parsed = Parse("ext", &Sample());

	assert_eq!(Parsed.ID, "test.ext");

	assert_eq!(Parsed.Publisher, "test");

	assert_eq!(Parsed.Name, "ext");

	assert_eq!(Parsed.Version, "1.2.3");

	assert_eq!(Parsed.Main.as_deref(), Some("./out/main.js"));

	assert_eq!(Parsed.Commands, vec!["test.cmd".to_string()]);

	assert!(!Parsed.Menus.is_empty());

	assert_eq!(Parsed.Menus[0].Menu, "commandPalette");

	assert!(!Parsed.Keybindings.is_empty());

	assert!(!Parsed.Configurations.is_empty());

	assert_eq!(Parsed.Configurations[0].Key, "test.enabled");

	assert!(!Parsed.ConfigurationDefaults.is_empty());

	assert!(!Parsed.Views.is_empty());

	assert!(!Parsed.ViewContainers.is_empty());

	assert!(!Parsed.Languages.is_empty());

	assert_eq!(
		Parsed.EnabledAPIProposals,
		vec!["workspaceFolderLocations".to_string()]
	);

	assert!(!Parsed.Sections.is_empty());

	let Row = ToFactRow(&Parsed, "ext");

	assert_eq!(Row["ID"], "test.ext");

	assert_eq!(Row["Version"], "1.2.3");

	assert_eq!(Row["Main"], "./out/main.js");

	assert_eq!(Row["Browser"], "");

	assert_eq!(Row["Commands"], json!(["test.cmd"]));

	assert_eq!(
		Row["NormalizedActivationEvents"]
			.as_array()
			.expect("normalized activation events")
			.iter()
			.any(|Each| {
				Each == "onTerminalProfile:extension.js-debug.debugTerminal"
			}),
		true
	);

	let Wire = Normalized(&Parsed);

	assert_eq!(Wire["schema"], Schema);

	assert_eq!(Wire["identifier"]["value"], "test.ext");

	assert_eq!(Wire["identifier"]["_lower"], "test.ext");

	assert_eq!(Wire["displayName"], "Sample Extension");

	assert_eq!(Wire["contributionRows"]["commands"], json!(["test.cmd"]));

	assert_eq!(Wire["activationEvents"], Row["NormalizedActivationEvents"]);

	assert!(Wire.get("manifest").is_none());

	assert_eq!(Wire["categories"], json!(["SCM Providers"]));

	assert_eq!(Wire["aiKey"], "sample-ai-key");

	assert_eq!(Wire["extensionKind"], json!(["workspace"]));

	let Restored =
		ParseNormalized(&Wire).expect("normalized row round-trips");

	assert_eq!(Restored, Parsed);

	assert_eq!(Normalized(&Restored), Wire);
}

use serde_json::json;

use crate::ExtensionManifest::Parse::Fn as Parse;
use crate::ExtensionManifest::Projection::Normalized::Fn as Normalized;
use crate::ExtensionManifest::Projection::ParseNormalized::Fn as ParseNormalized;
use crate::ExtensionManifest::Projection::ToFactRow::Fn as ToFactRow;
use crate::ExtensionManifest::Schema::Const as Schema;

use super::Sample::Fn as Sample;
