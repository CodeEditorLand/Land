//! # DevLog::State::Dedup: the process-global dedup buffer

/// Process-global dedup buffer.
pub static Const: Mutex<DedupState> =
	Mutex::new(DedupState { Count: 0, LastKey: String::new() });

use std::sync::Mutex;

use super::DedupState::StateDedupState as DedupState;
