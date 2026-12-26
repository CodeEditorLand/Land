//! # DevLog::Filter::EnabledTags: the sampled enabled tags

pub(in crate::DevLog) fn Fn() -> &'static Vec<String> {

	TagCache.get_or_init(|| {
		match std::env::var("Trace") {
			Ok(Val) => {
				Val.split(',').map(|Each| Each.trim().to_lowercase()).collect()
			},

			Err(_) => vec![],
		}
	})
}

use crate::DevLog::State::Cache::TagCache::Const as TagCache;
