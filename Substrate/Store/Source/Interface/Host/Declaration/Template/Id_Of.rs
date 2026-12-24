//! # LibraryStore::Interface::Host::Declaration::Template::Id_Of

use super::*;

/// The canonical id of one host template: `HostTemplate/<Host>/<Contract>`.
pub fn Fn(Host:&str, Contract:&str) -> String {
	format!("HostTemplate/{Host}/{Contract}")
}
