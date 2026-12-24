//! # DevLog::State::Dedup: the process-global dedup buffer

use std::sync::Mutex;

use super::DedupState::Struct as DedupState;

/// Process-global dedup buffer.
pub static Const:Mutex<DedupState> =
	Mutex::new(DedupState { Count:0, LastKey:String::new() });
