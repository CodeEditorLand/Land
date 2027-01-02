//! # LibraryStore::Lifecycle::FlowProjection::Defaults_Decl: the stored projection of the boot `Advance` template for the desktop selection: the rails are on, the output is a token

/// The stored projection of the boot `Advance` template for the desktop
/// selection: the rails are on, the output is a token.
pub(super) fn Fn() -> Vec<Type> {
	let mut Row = Type {
		Digest: String::new(),

		ID: ID_Of::Fn("ControlFlow/Boot.Advance", "Desktop"),

		Output_Digest: String::from("pending"),

		Output_Kind: String::from("Token"),

		Rails: vec![
			String::from("Rail/Capability.TauriIPC=On"),
			String::from("Rail/Feature.Telemetry.Marks=On"),
			String::from("Rail/Policy.Catch=On"),
		],

		Selection: String::from("Desktop"),

		Status: String::from("Stale"),

		Template: String::from("ControlFlow/Boot.Advance"),
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
