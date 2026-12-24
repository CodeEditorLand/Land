//! # CLI::Run::Inspect::Records: the record readers: hosts, keys, schemas and services
//!
//! Router for the record children; each child owns its contract.

#[path = "Host.rs"]
pub mod Host;

#[path = "Hosts.rs"]
pub mod Hosts;

#[path = "Key.rs"]
pub mod Key;

#[path = "Schema_Show.rs"]
pub mod Schema_Show;

#[path = "Services.rs"]
pub mod Services;
