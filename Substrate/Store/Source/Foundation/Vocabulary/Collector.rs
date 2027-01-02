//! # Store::Foundation::Vocabulary::Collector: the collector names the mechanism rows point at
//!
//! Used by: Store (`Mechanism` rows), Rest (the `Fact` collectors name the
//! mechanism they feed).
//!
//! ## Contract
//!
//! - Declares one leaf per constant of the `Collector` vocabulary; each leaf
//!   holds one nameless `Const` naming its exact value. Leaves: `Pending`,
//!   `Channels`, `Proxies`, `Commands`, `Keybindings`, `Menus`,
//!   `Extension_Points`, `Services`.
//!
//! ## Limits
//!
//! - Each leaf is a constant declaration; no runtime behavior.

#[path = "Collector/Pending.rs"]
pub mod Pending;

#[path = "Collector/Channels.rs"]
pub mod Channels;

#[path = "Collector/Proxies.rs"]
pub mod Proxies;

#[path = "Collector/Commands.rs"]
pub mod Commands;

#[path = "Collector/Keybindings.rs"]
pub mod Keybindings;

#[path = "Collector/Menus.rs"]
pub mod Menus;

#[path = "Collector/Extension_Points.rs"]
pub mod Extension_Points;

#[path = "Collector/Services.rs"]
pub mod Services;
