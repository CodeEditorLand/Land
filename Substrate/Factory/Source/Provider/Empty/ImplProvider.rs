//! # Factory::Provider::Empty::ImplProvider: Empty implements Provider
//!
//! ## Contract
//!
//! - `impl Provider::Trait for Empty::Struct`: default `Resolve` (unknown) and
//!   `Watch` (none).
//!
//! ## Limits
//!
//! - Uses the trait defaults only.

impl super::super::Provider::ProviderProvider for super::ProviderEmpty {}
