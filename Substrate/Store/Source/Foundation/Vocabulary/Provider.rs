//! # Store::Foundation::Vocabulary::Provider: the provider words a surface row carries
//!
//! Used by: Store (`Surface` validation), Maintain (inventory projections).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Provider` vocabulary; each leaf
//!   holds one nameless `Const` naming its exact value. Leaves: `Native`,
//!   `Upstream`, `Emulated`, `Remote`, `Discard`, `Unknown`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

#[path = "Provider/Native.rs"]
pub mod Native;

#[path = "Provider/Upstream.rs"]
pub mod Upstream;

#[path = "Provider/Emulated.rs"]
pub mod Emulated;

#[path = "Provider/Remote.rs"]
pub mod Remote;

#[path = "Provider/Discard.rs"]
pub mod Discard;

#[path = "Provider/Unknown.rs"]
pub mod Unknown;
