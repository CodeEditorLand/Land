//! # Identity::BuildInfo::Render::Rust: render the build info as Rust constants
//!
//! ## Contract
//!
//! - `Fn(Info:&Struct) -> String`: render one `pub const` per field, the
//!   feature slice, the OTLP resource attribute projection
//!   (`Telemetry_Attributes`) and the update projection (`Update_Version`,
//!   `Update_Channel`).
//! - Deterministic: the same record yields identical text; no timestamps.
//!
//! ## Limits
//!
//! - Does not write the module; the generator owns the write decision through
//!   `Codegen::Engine::Emit::Write`.

/// Render the build info as Rust constants.
pub fn Fn(Info:&BuildInfoModelRow) -> String {
	let mut Out = String::from(
		"//! # BuildInfo: generated build version metadata\n//!\n//! Projected from `Element/Sky/Public/product.json` and the resolved build\n//! environment by `Maintain Codegen Identity`; consume through\n//! `Common::Generated::BuildInfo`. Do not edit by hand.\n\n",
	);

	Constant(&mut Out, "Schema", &Info.Schema);

	Constant(&mut Out, "Product", &Info.Product);

	Constant(&mut Out, "Version", &Info.Version);

	Constant(&mut Out, "Channel", &Info.Channel);

	Constant(&mut Out, "Commit", &Info.Commit);

	Constant(&mut Out, "Build_Date", &Info.Build_Date);

	Constant(&mut Out, "Build_Kind", &Info.Build_Kind);

	Constant(&mut Out, "Platform", &Info.Platform);

	Out.push_str("/// The Cargo feature set of this build.\n");

	if Info.Features.is_empty() {
		Out.push_str("pub const Features:&[&str] = &[];\n\n");
	} else {
		Out.push_str("pub const Features:&[&str] = &[\n");

		for Each in &Info.Features {
			Out.push_str(&format!("\t{:?},\n", Each));
		}

		Out.push_str("];\n\n");
	}

	Out.push_str(
		"/// OTLP resource attributes projected from this build info.\n",
	);

	Out.push_str("pub const Telemetry_Attributes:&[(&str, &str)] = &[\n");

	Out.push_str("\t(\"service.version\", Version),\n");

	Out.push_str("\t(\"land.build.channel\", Channel),\n");

	Out.push_str("\t(\"land.build.kind\", Build_Kind),\n");

	Out.push_str("\t(\"land.build.platform\", Platform),\n");

	Out.push_str("];\n\n");

	Out.push_str("/// The update feed's current version projection.\n");

	Out.push_str("pub const Update_Version:&str = Version;\n\n");

	Out.push_str("/// The update feed's channel projection.\n");

	Out.push_str("pub const Update_Channel:&str = Channel;\n");

	Out
}

fn Constant(Out:&mut String, Name:&str, Value:&str) {
	Out.push_str(&format!("/// The `{Name}` field of this build.\n"));

	Out.push_str(&format!("pub const {Name}:&str = {:?};\n\n", Value));
}

use super::super::Model::BuildInfoModelRow;
