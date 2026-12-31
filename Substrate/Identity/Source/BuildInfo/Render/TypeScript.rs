//! # Identity::BuildInfo::Render::TypeScript: render the build info as TypeScript constants
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: render one `BuildInfo` `as const` object
//!   with every field, the OTLP attribute projection
//!   (`BuildInfoTelemetryAttributes`) and the update projection
//!   (`BuildInfoUpdateVersion`, `BuildInfoUpdateChannel`).
//! - Deterministic: the same record yields identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write the module; the generator owns the write decision.

/// Render the build info as TypeScript constants.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	let mut Out = String::from(
		"// Single source of truth: Element/Sky/Public/product.json and the resolved build environment.\n//\n// Every TypeScript consumer imports this module instead of hardcoding build\n// version metadata.\n\n",
	);

	Out.push_str("/** The typed build version metadata for this build. */\n");

	Out.push_str("export const BuildInfo = {\n");

	Field(&mut Out, "Schema", &Quote(&Info.Schema));

	Field(&mut Out, "Product", &Quote(&Info.Product));

	Field(&mut Out, "Version", &Quote(&Info.Version));

	Field(&mut Out, "Channel", &Quote(&Info.Channel));

	Field(&mut Out, "Commit", &Quote(&Info.Commit));

	Field(&mut Out, "Build_Date", &Quote(&Info.Build_Date));

	Field(&mut Out, "Build_Kind", &Quote(&Info.Build_Kind));

	Field(&mut Out, "Platform", &Quote(&Info.Platform));

	Out.push_str("\tFeatures: [");

	for (Index, Each) in Info.Features.iter().enumerate() {
		if Index > 0 {
			Out.push_str(", ");
		}

		Out.push_str(&Quote(Each));
	}

	Out.push_str("] as readonly string[],\n");

	Out.push_str("} as const;\n\n");

	Out.push_str(
		"/** OTLP resource attributes projected from this build info. */\n",
	);

	Out.push_str(
		"export const BuildInfoTelemetryAttributes: readonly {\n\treadonly key: string;\n\treadonly value: string;\n}[] = [\n",
	);

	for (Key, Value) in Attributes(Info) {
		Out.push_str(&format!(
			"\t{{ key: {}, value: {} }},\n",
			Quote(Key),
			Quote(&Value)
		));
	}

	Out.push_str("];\n\n");

	Out.push_str("/** The update feed's current version projection. */\n");

	Out.push_str(
		"export const BuildInfoUpdateVersion = BuildInfo.Version;\n\n",
	);

	Out.push_str("/** The update feed's channel projection. */\n");

	Out.push_str("export const BuildInfoUpdateChannel = BuildInfo.Channel;\n");

	Out
}

fn Field(Out:&mut String, Name:&str, Value:&str) {
	Out.push_str(&format!("\t{Name}: {Value},\n"));
}

fn Quote(Value:&str) -> String {
	serde_json::to_string(Value).unwrap_or_else(|_| String::from("\"\""))
}

fn Attributes(Info:&BuildInfoModelRow) -> Vec<(&'static str, String)> {
	vec![
		("service.version", Info.Version.clone()),
		("land.build.channel", Info.Channel.clone()),
		("land.build.kind", Info.Build_Kind.clone()),
		("land.build.platform", Info.Platform.clone()),
	]
}

use super::super::Model::BuildInfoModelRow;
