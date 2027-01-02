//! # LibraryStore::Lifecycle::ControlFlow::Defaults_Decl: the stored template for the boot `Advance` step: the probe, the call and the fallback probe, with their rail ports

/// The stored template for the boot `Advance` step: the probe, the call and
/// the fallback probe, with their rail ports.
pub(super) fn Fn() -> Vec<Type> {
	let mut Row = Type {
		Args: vec![String::from("Phase")],

		Digest: String::new(),

		ID: String::from("ControlFlow/Boot.Advance"),

		Kind: String::from("Sequence"),

		Ports: vec![
			String::from("Rail/Capability.TauriIPC"),
			String::from("Rail/Feature.Telemetry.Marks"),
			String::from("Rail/Policy.Catch"),
		],

		Site: String::from(
			"Element/Rest/Configuration/Source/Rewrite/Program/Boot/Main.ts:\
			 46",
		),

		Steps: vec![
			String::from("Probe(land:wb:phase:{Phase}:sent)"),
			String::from(
				"Call(MountainIPCInvoke, lifecycle:advancePhase, [Phase])",
			),
			String::from("Probe(land:wb:phase:{Phase}:threw)"),
		],
	};

	Row.Digest = Digest_For::Fn(&Row);

	vec![Row]
}

use super::*;
