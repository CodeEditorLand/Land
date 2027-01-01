//! # Identity::BuildInfo::Tests: pure tests for collection and every projection

/// Collect normalizes, deduplicates and sorts features and fills declared
/// defaults.
#[test]
fn Collect_Normalizes_Deduplicates_And_Defaults_Features() {
	let Input = super::Input::BuildInfoInputRow {
		Product: String::from("FIDDEE"),

		Version: String::from("1.118.0"),

		Channel: String::from("development"),

		Commit: String::from("dev"),

		Build_Date: None,

		Build_Kind: None,

		Platform: None,

		Features: vec![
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

	assert!(Info.Features.windows(2).all(|Pair| Pair[0] < Pair[1]));

	assert!(Info.Features.contains(&String::from("MistWebSocket")));

	assert!(Info.Features.contains(&String::from("Reactor")));
}

/// Collect refuses an empty required field and names it.
#[test]
fn Collect_Refuses_Empty_Required_Field() {
	let Input = super::Input::BuildInfoInputRow {
		Product: String::from("FIDDEE"),

		Version: String::from("  "),

		Channel: String::from("development"),

		Commit: String::from("dev"),

		Build_Date: None,

		Build_Kind: None,

		Platform: None,

		Features: Vec::new(),
	};

	let Error =
		super::Collect::Fn(&Input).expect_err("empty version is refused");

	assert!(Error.contains("version"));
}

/// Every renderer is deterministic and structured projections round-trip the
/// record values through their wire form.
#[test]
fn Render_Deterministically_And_Preserve_Record_In_Structured_Projections() {
	let Info = Fixture();

	assert_eq!(super::Render::Rust::Fn(&Info), super::Render::Rust::Fn(&Info));

	assert_eq!(
		super::Render::TypeScript::Fn(&Info),
		super::Render::TypeScript::Fn(&Info)
	);

	assert_eq!(super::Render::JSON::Fn(&Info), super::Render::JSON::Fn(&Info));

	assert_eq!(super::Render::HTML::Fn(&Info), super::Render::HTML::Fn(&Info));

	assert_eq!(super::Render::Docs::Fn(&Info), super::Render::Docs::Fn(&Info));

	assert_eq!(
		super::Render::Tauri::Fn(&Info),
		super::Render::Tauri::Fn(&Info)
	);

	assert_eq!(
		super::Render::Telemetry::Fn(&Info),
		super::Render::Telemetry::Fn(&Info)
	);

	assert_eq!(
		super::Render::Update::Fn(&Info),
		super::Render::Update::Fn(&Info)
	);

	let JSON: serde_json::Value =
		serde_json::from_str(&super::Render::JSON::Fn(&Info))
			.expect("valid JSON projection");

	assert_eq!(JSON["schema"], Info.Schema);

	assert_eq!(JSON["version"], Info.Version);

	assert_eq!(JSON["features"][0], Info.Features[0]);

	let Tauri: serde_json::Value =
		serde_json::from_str(&super::Render::Tauri::Fn(&Info))
			.expect("valid Tauri projection");

	assert_eq!(Tauri["version"], Info.Version);

	let Telemetry: serde_json::Value =
		serde_json::from_str(&super::Render::Telemetry::Fn(&Info))
			.expect("valid telemetry projection");

	assert_eq!(Telemetry[0]["value"]["stringValue"], Info.Version);

	let Update: serde_json::Value =
		serde_json::from_str(&super::Render::Update::Fn(&Info))
			.expect("valid update projection");

	assert_eq!(Update["currentVersion"], Info.Version);

	assert_eq!(Update["channel"], Info.Channel);
}

/// HTML escaping keeps a hostile commit or product from breaking the tag.
#[test]
fn Escape_Hostile_HTML_Attribute_Values() {
	let mut Info = Fixture();

	Info.Commit = String::from("a\"b<c>&d");

	let HTML = super::Render::HTML::Fn(&Info);

	assert!(HTML.contains("commit=a&quot;b&lt;c&gt;&amp;d"));

	assert!(!HTML.contains("a\"b"));
}

fn Fixture() -> super::Model::Struct {
	super::Model::Struct {
		Schema: String::from("land.build-info/1"),

		Product: String::from("FIDDEE"),

		Version: String::from("1.118.0"),

		Channel: String::from("stable"),

		Commit: String::from("abc123"),

		Build_Date: String::from("2026-12-28T00:00:00Z"),

		Build_Kind: String::from("product"),

		Platform: String::from("windows-x86_64"),

		Features: vec![String::from("Reactor")],
	}
}
