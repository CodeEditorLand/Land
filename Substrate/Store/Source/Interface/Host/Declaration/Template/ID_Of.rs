//! # LibraryStore::Interface::Host::Declaration::Template::ID_Of: the canonical id of one host template: `HostTemplate/<Host>/<Contract>`

/// The canonical id of one host template: `HostTemplate/<Host>/<Contract>`.
pub fn Fn(Host: &str, Contract: &str) -> String {
	format!("HostTemplate/{Host}/{Contract}")
}

use super::*;
