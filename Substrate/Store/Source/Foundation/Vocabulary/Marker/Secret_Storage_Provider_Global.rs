//! # Store::Foundation::Vocabulary::Marker::Secret_Storage_Provider_Global: the global the route boot installs the native workbench secret provider
//!
//! ## Contract
//!
//! - `Const`: `__LAND_SECRET_STORAGE_PROVIDER__`; the marker this leaf names.
//!   The item documentation records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The global the route boot installs the native workbench secret provider
/// on.
///
/// Used by: Rest (`Rewrite::Resource::SecretStorage`), Sky
/// (`Bridge/Function/InstallSecretStorageProvider`).
pub const Const: &str = "__LAND_SECRET_STORAGE_PROVIDER__";
