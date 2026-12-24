//! # LibraryStore::Test::Support::Interface: Interface test helpers
//!
//! ## Contract
//!
//! - Schema index: declares the helper fixtures of the Interface targets.

#[path = "Interface/Boundary.rs"]
pub mod Boundary;

#[path = "Interface/DialectFamily.rs"]
pub mod DialectFamily;

#[path = "Interface/Export.rs"]
pub mod Export;

#[path = "Interface/ExportDialectCheck.rs"]
pub mod ExportDialectCheck;

#[path = "Interface/ExportFamily.rs"]
pub mod ExportFamily;

#[path = "Interface/Host.rs"]
pub mod Host;

#[path = "Interface/HostOverride.rs"]
pub mod HostOverride;

#[path = "Interface/HostProvider.rs"]
pub mod HostProvider;

#[path = "Interface/RecurseFamily.rs"]
pub mod RecurseFamily;
