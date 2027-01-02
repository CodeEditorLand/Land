//! # LibraryStore::Inventory::Provider::Swallow_Rules: the runtime shim rule each active provider maps to: `(pattern, action, redirect_to)` for `SwallowMap`, sorted by pattern

/// The runtime shim rule each active provider maps to:
/// `(pattern, action, redirect_to)` for `SwallowMap`, sorted by pattern.
/// `Native`/`Remote` swallow to the owner, `Emulated` swallows to the
/// emulated target, `Upstream` passes through, `Discard` drops.
pub fn Fn(Providers: &[Type]) -> Vec<(String, String, String)> {
	let mut Out: Vec<(String, String, String)> = Vec::new();

	for Each in Providers {
		if Each.State != "Active" {
			continue;
		}

		let (Action, Redirect) = match Each.Kind.as_str() {
			"Native" | "Remote" => ("SWALLOW", Each.Owner.as_str()),

			"Emulated" => ("SWALLOW", "Emulated"),

			"Upstream" => ("PASSTHROUGH", "None"),

			"Discard" => ("DISCARD", "None"),

			_ => continue,
		};

		Out.push((
			Each.Channel.clone(),
			String::from(Action),
			String::from(Redirect),
		));
	}

	Out.sort_by(|A, B| A.0.cmp(&B.0));

	Out
}

use super::*;
