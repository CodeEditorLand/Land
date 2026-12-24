//! # Factory::Test::Support::Defaults::ImplProvider: default provider trait
//!
//! ## Contract
//!
//! - `Provider::Trait` for `Struct` with every method left at its default.

use super::Struct;

use Factory::Provider::Provider;

impl Provider::Trait for Struct {}
