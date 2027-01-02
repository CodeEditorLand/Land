//! # LibraryStore::Projection::Subscription::Defaults_Decl: the authored subscriptions for the current rails

/// The authored subscriptions for the current rails.
pub(super) fn Fn() -> Vec<Type> {
	let Row = |ID: &str, Rail: &str, Consumer: &str, Detail: &str| {
		Type {
			Consumer: String::from(Consumer),

			Detail: String::from(Detail),

			ID: String::from(ID),

			Rail: String::from(Rail),
		}
	};

	vec![
		Row(
			"cfg:CommandRelay",
			"Capability/CommandRelay",
			"Cfg",
			&Compositional::Cfg::Capability::Capability_Flag::Fn(
				"CommandRelay",
			),
		),
		Row(
			"cfg:Window",
			"Capability/Window",
			"Cfg",
			&Compositional::Cfg::Capability::Capability_Flag::Fn("Window"),
		),
		Row(
			"cfg:DocumentService",
			"Capability/DocumentService",
			"Cfg",
			&Compositional::Cfg::Capability::Capability_Flag::Fn(
				"DocumentService",
			),
		),
		Row(
			"projection:Rails",
			"Capability/CommandRelay",
			"Projection",
			"Rails.md",
		),
	]
}

use super::*;
