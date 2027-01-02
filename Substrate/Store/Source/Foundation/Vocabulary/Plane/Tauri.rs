//! # Store::Foundation::Vocabulary::Plane::Tauri: the Tauri host
//!
//! ## Contract
//!
//! - `Const`: `Tauri`; the plane name this leaf names. The item documentation
//!   records which products use it.
//!
//! ## Limits
//!
//! - A constant declaration; no runtime behavior.

/// The Tauri host.
///
/// Used by: Store, Mountain.
pub const Const: &str = "Tauri";
