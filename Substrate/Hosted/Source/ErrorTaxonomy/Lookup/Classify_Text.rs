//! # Hosted::ErrorTaxonomy::Lookup::Classify_Text: classify free text into one taxonomy row

/// Classify free text into a taxonomy row: an explicit `code: ` prefix wins,
/// then common filesystem/transport/serialization phrases, then `Fallback`.
pub fn Fn(Text: &str, Fallback: &str) -> &'static Struct {
	if let Some((Prefix, _)) = Text.split_once(": ") {
		if let Some(Entry) = Find::Fn(Prefix.trim()) {
			return Entry;
		}
	}

	let Lower = Text.to_ascii_lowercase();

	let Matched = if Lower.contains("invalid frame") {
		Some("common.transport.invalid-frame")
	} else if Lower.contains("not found") || Lower.contains("no such file") {
		Some("common.filesystem.not-found")
	} else if Lower.contains("permission denied")
		|| Lower.contains("access is denied")
	{
		Some("common.filesystem.permission-denied")
	} else if Lower.contains("already exists") {
		Some("common.filesystem.already-exists")
	} else if Lower.contains("timed out")
		|| Lower.contains("timeout")
		|| Lower.contains("deadline")
	{
		Some("common.transport.timeout")
	} else if Lower.contains("cancelled") || Lower.contains("canceled") {
		Some("common.transport.cancelled")
	} else if Lower.contains("not implemented")
		|| Lower.contains("unimplemented")
	{
		Some("common.feature.not-implemented")
	} else if Lower.contains("unavailable") {
		Some("common.transport.unavailable")
	} else if Lower.contains("serializ") || Lower.contains("deserializ") {
		Some("common.serialization.failed")
	} else if Lower.contains("poison") {
		Some("common.state.lock-poisoned")
	} else if Lower.contains("invalid argument") || Lower.contains("invalid") {
		Some("common.argument.invalid")
	} else {
		None
	};

	Matched.map(Classify::Fn).unwrap_or_else(|| Classify::Fn(Fallback))
}

use super::super::Entry::Struct;
use super::Classify;
use super::Find;
