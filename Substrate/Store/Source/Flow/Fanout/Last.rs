//! # LibraryStore::Flow::Fanout::Last

/// Fan the last committed transaction out: `Plan` over `Last_Written`.
pub fn Fn(Store: &Path) -> Result<FlowFanout, String> {
	let Table = Last_Written::Fn(Store)?;

	Plan::Fn(Store, &Table)
}

use super::*;
