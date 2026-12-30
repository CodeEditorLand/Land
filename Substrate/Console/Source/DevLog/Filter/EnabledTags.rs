//! # DevLog::Filter::EnabledTags: the sampled enabled tags

pub(in crate::DevLog) fn Fn() -> &'static Vec<String> {

	TagCache.get_or_init(|| {
		match Hosted::Environment::Typed::ReadTrace() {
			Some(Val) => {
				Val.split(',').map(|Each| Each.trim().to_lowercase()).collect()
			},

			None => vec![],
		}
	})
}

use crate::DevLog::State::Cache::TagCache::Const as TagCache;
