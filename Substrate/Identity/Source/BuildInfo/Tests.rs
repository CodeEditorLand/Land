//! # Identity::BuildInfo::Tests: pure tests for collection and every projection

/// Collect normalizes features and fills declared defaults.
#[test]
fn Collect_Normalizes_And_Sorts_Features() {

	let Input = super::Input::Struct {
		Product:String::from("FIDDEE"),

		Version:String::from("1.118.0"),

		Channel:String::from("development"),

		Commit:String::from("dev"),

		Build_Date:None,

		Build_Kind:None,

		Platform:None,

		Features:vec![
			String::from("Reactor"),

			String::from(" MistWebSocket "),

			String::from("Reactor"),

			String::new(),
		],
	};

	let Info = super::Collect::Fn(&Input).expect("valid input");

	assert_eq!(Info.Schema, "land.build-info/1");

	assert_eq!(Info.Build_Date, "unknown");

	assert_eq!(Info.Build_Kind, "product");

	assert_eq!(
		Info.Platform,

		format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
	);

	assert_eq!(Info.Features, vec!["MistWebSocket", "Reactor"]);
}

/// Collect refuses an empty required field and names it.
#[test]
fn Collect_Refuses_Empty_Required_Fields() {

	let Input = super::Input::Struct {
		Product:String::from("FIDDEE"),

		Version:String::from("  "),

		Channel:String::from("development"),

		Commit:String::from("dev"),

		Build_Date:None,

		Build_Kind:None,

		Platform:None,

		Features:Vec::new(),
	};

	let Error =
		super::Collect::Fn(&Input).expect_err("empty version is refused");

	assert!(Error.contains("version"));
}

/// Every renderer is deterministic and carries the record values.
#[test]
fn Render_Is_Deterministic_And_Carries_Every_Field() {

	let Info = Fixture();

	assert_eq!(super::Render::Rust::Fn(&Info), super::Render::Rust::Fn(&Info));

	assert_eq!(
		super::Render::TypeScript::Fn(&Info),

		super::Render::TypeScript::Fn(&Info)
	);

	assert_eq!(super::Render::JSON::Fn(&Info), super::Render::JSON::Fn(&Info));

	let Rust = super::Render::Rust::Fn(&Info);

	for Expected in [
		"pub const Version:&str = \"1.118.0\";",

		"pub const Channel:&str = \"stable\";",

		"pub const Commit:&str = \"abc123\";",

		"pub const Build_Kind:&str = \"product\";",

		"pub const Platform:&str = \"windows-x86_64\";",

		"\t\"Reactor\",",

		"(\"service.version\", Version)",

		"pub const Update_Version:&str = Version;",
	] {
		assert!(Rust.contains(Expected), "rust projection misses {Expected}");
	}

	let TypeScript = super::Render::TypeScript::Fn(&Info);

	for Expected in [
		"export const BuildInfo = {",

		"Version: \"1.118.0\"",

		"Channel: \"stable\"",

		"Features: [\"Reactor\"] as readonly string[]",

		"export const BuildInfoTelemetryAttributes",

		"export const BuildInfoUpdateVersion = BuildInfo.Version;",
	] {
		assert!(
			TypeScript.contains(Expected),

			"typescript projection misses {Expected}"
		);
	}

	let JSON = super::Render::JSON::Fn(&Info);

	let Parsed:serde_json::Value =
		serde_json::from_str(&JSON).expect("valid JSON projection");

	assert_eq!(Parsed["schema"], "land.build-info/1");

	assert_eq!(Parsed["version"], "1.118.0");

	assert_eq!(Parsed["features"][0], "Reactor");
}

/// Tauri, HTML, telemetry, update and docs projections carry the record.
#[test]
fn Target_Projections_Carry_The_Record() {

	let Info = Fixture();

	let Tauri:serde_json::Value =
		serde_json::from_str(&super::Render::Tauri::Fn(&Info))
			.expect("valid Tauri projection");

	assert_eq!(Tauri["version"], "1.118.0");

	let HTML = super::Render::HTML::Fn(&Info);

	assert!(HTML.contains("name=\"land-build-info\""));

	assert!(HTML.contains("version=1.118.0"));

	assert!(HTML.contains("name=\"land-product-version\" content=\"1.118.0\""));

	let Telemetry:serde_json::Value =
		serde_json::from_str(&super::Render::Telemetry::Fn(&Info))
			.expect("valid telemetry projection");

	assert_eq!(Telemetry[0]["key"], "service.version");

	assert_eq!(Telemetry[0]["value"]["stringValue"], "1.118.0");

	let Update:serde_json::Value =
		serde_json::from_str(&super::Render::Update::Fn(&Info))
			.expect("valid update projection");

	assert_eq!(Update["currentVersion"], "1.118.0");

	assert_eq!(Update["channel"], "stable");

	let Docs = super::Render::Docs::Fn(&Info);

	assert!(Docs.contains("# BuildInfo"));

	assert!(Docs.contains("- **Version**: 1.118.0"));

	assert!(Docs.contains("`Reactor`"));
}

/// HTML escaping keeps a hostile commit or product from breaking the tag.
#[test]
fn Html_Escapes_Attribute_Values() {

	let mut Info = Fixture();

	Info.Commit = String::from("a\"b<c>&d");

	let HTML = super::Render::HTML::Fn(&Info);

	assert!(HTML.contains("commit=a&quot;b&lt;c&gt;&amp;d"));

	assert!(!HTML.contains("a\"b"));
}

fn Fixture() -> super::Model::Struct {

	super::Model::Struct {
		Schema:String::from("land.build-info/1"),

		Product:String::from("FIDDEE"),

		Version:String::from("1.118.0"),

		Channel:String::from("stable"),

		Commit:String::from("abc123"),

		Build_Date:String::from("2026-12-28T00:00:00Z"),

		Build_Kind:String::from("product"),

		Platform:String::from("windows-x86_64"),

		Features:vec![String::from("Reactor")],
	}
}
