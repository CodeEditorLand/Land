//! # Factory::Test::Support::TempRoot: fresh scratch root per test
//!
//! ## Contract
//!
//! - `Fn(<Name>) -> PathBuf`: a fresh `<temp>/FactoryExpand-<Name>-<pid>`
//!   directory, removed first when it exists and recreated empty.

/// A fresh scratch root keyed by process id.
pub fn Fn(Name:&str) -> PathBuf {

	TestSupport::Scratch::Dir::Fn("FactoryExpand", Name)
}

use std::path::PathBuf;
