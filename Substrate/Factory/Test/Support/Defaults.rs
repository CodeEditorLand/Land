//! # Factory::Test::Support::Defaults: a provider that overrides nothing
//!
//! ## Contract
//!
//! - `SupportDefaults`: a provider that uses the trait defaults for `Resolve`
//!   and `Watch`.

pub mod ImplProvider;

/// Provider that overrides nothing, exercising the trait defaults.
pub struct SupportDefaults;
