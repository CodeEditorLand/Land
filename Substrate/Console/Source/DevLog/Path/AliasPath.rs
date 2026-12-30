//! # DevLog::Path::AliasPath: replace the app-data prefix with `$APP`

/// Replace the long app-data prefix with `$APP`.
pub fn Fn(Input:&str) -> String {

	match AppDataPrefix() {
		Some(Prefix) => Input.replace(Prefix.as_str(), "$APP"),

		None => Input.to_string(),
	}
}

use crate::DevLog::Path::AppDataPrefix::Fn as AppDataPrefix;
