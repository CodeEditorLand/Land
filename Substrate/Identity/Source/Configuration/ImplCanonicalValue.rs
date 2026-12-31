//! # Identity::Configuration::ImplCanonicalValue: Configuration is a canonical value
//!
//! ## Contract
//!
//! - `impl Canonical::Value for Configuration::Struct`.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::super::Canonical::Value for super::IdentityConfigurationRow {}
