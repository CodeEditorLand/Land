//! # DevLog::Filter::IsEnabled: whether a tag is enabled

/// Whether `Tag` is enabled through `Trace`.
///
/// The cached tag list is already lowercased once at load, so the per-call
/// comparison is ASCII case-insensitive without allocating a lowercased copy
/// of `Tag` on every `dev_log!` check.
pub fn Fn(Tag: &str) -> bool {
	let Tags = EnabledTags();

	if Tags.is_empty() {
		return false;
	}

	Tags.iter().any(|Each| {
		Each == "all" || Each == "short" || Each.eq_ignore_ascii_case(Tag)
	})
}

use crate::DevLog::Filter::EnabledTags::Fn as EnabledTags;
