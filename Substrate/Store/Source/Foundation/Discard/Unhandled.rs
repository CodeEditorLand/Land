//! # LibraryStore::Foundation::Discard::Unhandled: refuse a channel method no handler serves

use serde_json::Value;

/// Refuses a channel method no handler serves.
pub fn Fn(Command:&str) -> Result<Value, String> {
	Err(format!("IPC channel registered but unimplemented: {}", Command))
}
