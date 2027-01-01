//! # DevLog::State::Cache::PrefixCache: the sampled app-data prefix

pub(in crate::DevLog) static Const: OnceLock<Option<String>> = OnceLock::new();

use std::sync::OnceLock;
