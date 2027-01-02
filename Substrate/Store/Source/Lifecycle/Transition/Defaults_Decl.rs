//! # LibraryStore::Lifecycle::Transition::Defaults_Decl: the provider state machine's default edges: mock to native and back, mock to upstream, native back to upstream

/// The provider state machine's default edges: mock to native and back,
/// mock to upstream, native back to upstream.
pub(super) fn Fn() -> Vec<Type> {
	let Row = |ID: &str, From: &str, Event: &str, To: &str, Guard: &str| {
		let mut Each = Type {
			Derivation: String::from("Store::Transition::Defaults"),

			Digest: String::new(),

			Event: String::from(Event),

			From: String::from(From),

			Guard: String::from(Guard),

			ID: String::from(ID),

			Surface: String::from("*"),

			To: String::from(To),
		};

		Each.Digest = Digest_For::Fn(&Each);

		Each
	};

	vec![
		Row(
			"Emulated-to-Native",
			"Emulated",
			"Handler_Exists",
			"Native",
			"Handler_Exists && Tests_Pass && Capability.Compiled",
		),
		Row(
			"Native-to-Emulated",
			"Native",
			"Handler_Failed",
			"Emulated",
			"!Tests_Pass",
		),
		Row(
			"Emulated-to-Upstream",
			"Emulated",
			"Upstream_Available",
			"Upstream",
			"Upstream_Available",
		),
		Row(
			"Native-to-Upstream",
			"Native",
			"Retire_Native",
			"Upstream",
			"!Capability.Compiled",
		),
	]
}

use super::*;
