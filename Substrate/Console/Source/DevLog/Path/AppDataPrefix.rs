//! # DevLog::Path::AppDataPrefix: the app-data prefix aliased to `$APP`

/// The app-data prefix aliased to `$APP`, resolved once.
pub fn Fn() -> &'static Option<String> {
	PrefixCache.get_or_init(Detect_AppDataPrefix)
}

use crate::DevLog::Path::Detect_AppDataPrefix::Fn as Detect_AppDataPrefix;

use crate::DevLog::State::Cache::PrefixCache::Const as PrefixCache;
