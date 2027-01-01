//! # Factory::Provider::Empty: a provider with no values
//!
//! ## Contract
//!
//! - `ProviderEmpty`: a provider with no values; used by callers that need no
//!   build-time source.
//!
//! ## Limits
//!
//! - Resolves every key as unknown and watches no path.

pub mod ImplProvider;

/// A provider with no values; used by callers that need no build-time source.
pub struct ProviderEmpty;
