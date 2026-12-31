//! # Identity::Configuration::ImplSealed: Configuration is sealed
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for Configuration::Struct`.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::super::Canonical::sealed::Sealed for super::IdentityConfigurationRow {}
