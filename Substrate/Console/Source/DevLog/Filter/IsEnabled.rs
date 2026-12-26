//! # DevLog::Filter::IsEnabled: whether a tag is enabled

/// Whether `Tag` is enabled through `Trace`.
pub fn Fn(Tag:&str) -> bool {

	let Tags = EnabledTags();

	if Tags.is_empty() {
		return false;
	}

	let Lower = Tag.to_lowercase();

	Tags.iter()
		.any(|Each| Each == "all" || Each == "short" || Each == Lower.as_str())
}

use crate::DevLog::Filter::EnabledTags::Fn as EnabledTags;
