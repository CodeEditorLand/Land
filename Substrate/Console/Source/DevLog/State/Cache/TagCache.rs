//! # DevLog::State::Cache::TagCache: the sampled `Trace` tag list

pub(in crate::DevLog) static Const: OnceLock<Vec<String>> = OnceLock::new();

use std::sync::OnceLock;
