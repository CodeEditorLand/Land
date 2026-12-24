//! # DevLog::State::Cache::TagCache: the sampled `Trace` tag list

use std::sync::OnceLock;

pub(in crate::DevLog) static Const:OnceLock<Vec<String>> = OnceLock::new();
