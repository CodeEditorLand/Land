//! # LibraryStore::Contract::Surface: the routed service surface: channels, commands, proxies, routes, selections and services
//!
//! Router for the surface children; each child owns its contract.

#[path = "Channel.rs"]
pub mod Channel;

#[path = "Command.rs"]
pub mod Command;

#[path = "Proxy.rs"]
pub mod Proxy;

#[path = "Route.rs"]
pub mod Route;

#[path = "Selection.rs"]
pub mod Selection;

#[path = "Service.rs"]
pub mod Service;
