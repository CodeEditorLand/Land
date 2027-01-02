//! # Store::Foundation::Vocabulary::Provider: the provider words a surface row carries
//!
//! Used by: Store (`Surface` validation), Maintain (inventory projections).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Provider` vocabulary; each leaf
//!   holds one nameless `Const` naming its exact value.
//!   Leaves: `Native`, `Upstream`, `Emulated`, `Remote`, `Discard`, `Unknown`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

pub mod Native;
pub mod Upstream;
pub mod Emulated;
pub mod Remote;
pub mod Discard;
pub mod Unknown;
