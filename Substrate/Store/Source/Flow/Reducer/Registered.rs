//! # LibraryStore::Flow::Reducer::Registered: the handlers Elements registered at startup

/// The handlers Elements registered at startup, keyed by reducer id.
pub(super) static Const:OnceLock<
	std::sync::Mutex<Vec<(String, External::ReducerExternal)>>,

> = OnceLock::new();

use super::*;
