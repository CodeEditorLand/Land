//! # DevLog::Filter::IsShort: whether short mode is active

/// Whether `Trace=short` is active.
pub fn Fn() -> bool {

	*ShortMode.get_or_init(|| EnabledTags().iter().any(|Each| Each == "short"))
}

use crate::DevLog::{
	Filter::EnabledTags::Fn as EnabledTags,
	State::Cache::ShortMode::Const as ShortMode,
};
