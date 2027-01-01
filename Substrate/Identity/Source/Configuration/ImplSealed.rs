//! # Identity::Configuration::ImplSealed: Configuration is sealed
//!
//! ## Contract
//!
//! - `impl Canonical::sealed::Sealed for
//!   Configuration::IdentityConfigurationRow`.
//!
//! ## Limits
//!
//! - Marker impl only.

impl super::super::Canonical::sealed::Sealed
	for super::IdentityConfigurationRow
{
}
