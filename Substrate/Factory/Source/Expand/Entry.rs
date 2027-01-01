//! # Factory::Expand::Entry: expand with no provider
//!
//! ## Contract
//!
//! - `Fn(<Source>, <Local>, <Path>) -> Result<String, String>`: expands one
//!   authored source string into ordinary Rust source.
//!
//! ## Limits
//!
//! - Delegates to `WithProvider::Fn` with `Provider::Empty::ProviderEmpty`.

/// Expand one authored source string into ordinary Rust source.
pub fn Fn(Source: &str, Local: &[Table], Path: &str) -> Result<String, String> {
	super::WithProvider::Fn(Source, Local, Path, &Empty::ProviderEmpty)
}

use Lexical::Pipeline::Table::PipelineTable as Table;

use crate::Provider::Empty;
