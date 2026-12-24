//! # DevLog::State::Cache::ShortMode: the sampled short-mode flag

use std::sync::OnceLock;

pub(in crate::DevLog) static Const:OnceLock<bool> = OnceLock::new();
