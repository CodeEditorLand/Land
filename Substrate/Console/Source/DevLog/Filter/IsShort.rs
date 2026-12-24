//! # DevLog::Filter::IsShort: whether short mode is active

use crate::DevLog::Filter::EnabledTags::Fn as EnabledTags;

use crate::DevLog::State::Cache::ShortMode::Const as ShortMode;

/// Whether `Trace=short` is active.
pub fn Fn() -> bool {
	*ShortMode.get_or_init(|| EnabledTags().iter().any(|Each| Each == "short"))
}
