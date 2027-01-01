//! # Factory::Test::Support::Defaults::ImplProvider: default provider trait
//!
//! ## Contract
//!
//! - `Provider::ProviderProvider` for `Struct` with every method left at its
//!   default.

impl Provider::ProviderProvider for SupportDefaults {}

use Factory::Provider::Provider;

use super::SupportDefaults;
