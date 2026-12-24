//! # Factory::Test::Expand::Provider: provider defaults, empty provider and bind surface
//!
//! ## Contract
//!
//! - The default provider returns `Ok(None)` and watches nothing; the empty
//!   provider does the same; `Expand::WithProvider::Fn` resolves `Bind` through
//!   the provider and refuses unknown, failing or malformed binds.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Provider/Provider_Defaults_Empty_And_Bind_Surface.rs"]
pub mod Provider_Defaults_Empty_And_Bind_Surface;
