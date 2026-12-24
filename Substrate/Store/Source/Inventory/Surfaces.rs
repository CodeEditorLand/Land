//! # LibraryStore::Inventory::Surfaces: the surface inventory: keys, keybindings, mechanisms, menus, providers and surfaces
//!
//! Router for the surface children; each child owns its contract.

#[path = "Key.rs"]
pub mod Key;

#[path = "Keybinding.rs"]
pub mod Keybinding;

#[path = "Mechanism.rs"]
pub mod Mechanism;

#[path = "Menu.rs"]
pub mod Menu;

#[path = "Provider.rs"]
pub mod Provider;

#[path = "Surface.rs"]
pub mod Surface;
