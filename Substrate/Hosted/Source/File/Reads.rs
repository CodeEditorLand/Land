//! # Hosted::File::Reads: file reads and path resolution
//!
//! Router for the read children; each child owns its contract.

#[path = "Bytes.rs"]
pub mod Bytes;

#[path = "Canonical.rs"]
pub mod Canonical;

#[path = "Read.rs"]
pub mod Read;

#[path = "ReadOptional.rs"]
pub mod ReadOptional;

#[path = "ResolveMarked.rs"]
pub mod ResolveMarked;

#[path = "Workspace_Root.rs"]
pub mod Workspace_Root;
