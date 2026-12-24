//! # DevLog::State::Cache::PrefixCache: the sampled app-data prefix

use std::sync::OnceLock;

pub(in crate::DevLog) static Const:OnceLock<Option<String>> = OnceLock::new();
