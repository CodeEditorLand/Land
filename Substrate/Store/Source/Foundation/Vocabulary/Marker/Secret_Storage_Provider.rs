//! # Store::Foundation::Vocabulary::Marker::Secret_Storage_Provider: the browser workbench secret-storage provider rewrite marker
//!
//! ## Contract
//!
//! - `Const`: `/* __LAND_SECRET_STORAGE_PROVIDER_REWRITTEN__ */`; the marker
//!   this leaf names. The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The browser workbench secret-storage provider rewrite marker.
///
/// Used by: Rest (`Rewrite::Resource::SecretStorage`).
pub const Const: &str = "/* __LAND_SECRET_STORAGE_PROVIDER_REWRITTEN__ */";
