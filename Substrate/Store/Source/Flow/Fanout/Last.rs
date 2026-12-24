//! # LibraryStore::Flow::Fanout::Last

use super::*;

/// Fan the last committed transaction out: `Plan` over `Last_Written`.
pub fn Fn(Store:&Path) -> Result<Type, String> {
	let Table = Last_Written::Fn(Store)?;

	Plan::Fn(Store, &Table)
}
