//! # LibraryStore::Interface::Adapter: the host and extension boundary: boundary, extensions, extension points, hosts and substitutions
//!
//! Router for the adapter children; each child owns its contract.

#[path = "Boundary.rs"]
pub mod Boundary;

#[path = "Extension.rs"]
pub mod Extension;

#[path = "ExtensionPoint.rs"]
pub mod ExtensionPoint;

#[path = "Host.rs"]
pub mod Host;

#[path = "Substitution.rs"]
pub mod Substitution;
