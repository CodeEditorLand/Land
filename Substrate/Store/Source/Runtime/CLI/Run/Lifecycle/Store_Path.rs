//! # CLI::Run::Lifecycle::Store_Path: the `Store_Path` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> &std::path::Path`: the `Store_Path` verb
//!   handler; reads the argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// The store path argument every verb takes.
pub fn Fn(Arguments: &[String]) -> &std::path::Path {
	if Arguments.len() < 2 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	std::path::Path::new(&Arguments[1])
}
