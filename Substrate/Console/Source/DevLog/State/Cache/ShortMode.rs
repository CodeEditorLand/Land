//! # DevLog::State::Cache::ShortMode: the sampled short-mode flag

pub(in crate::DevLog) static Const: OnceLock<bool> = OnceLock::new();

use std::sync::OnceLock;
