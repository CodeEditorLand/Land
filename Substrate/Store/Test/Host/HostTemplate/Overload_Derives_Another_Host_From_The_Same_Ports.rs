//! # LibraryStore::Test::HostTemplate::Overload_Derives_Another_Host_From_The_Same_Ports: Overload Derives Another Host From The Same Ports
//!
//! ## Contract
//!
//! - `Fn` pins the `Overload_Derives_Another_Host_From_The_Same_Ports` case as
//!   authored.

#[test]
fn Fn() {

	let Tauri = Host::Declaration::Template::Defaults().remove(0);

	let Web = Host::Declaration::Template::Overload::Fn(
		&Tauri,

		"Web",

		&[String::from("Invoke=fetch('/invoke')")],

		"Wind/Host/Web",
	);

	assert_eq!(Web.ID, "HostTemplate/Web/IPC");

	assert_eq!(Web.Host, "Web");

	assert_eq!(Web.State, "Overload");

	assert_eq!(Web.Ports, Tauri.Ports);

	assert!(Host::Declaration::Template::Validate(Path::new(""), &Web).is_ok());
}

use std::path::Path;

use LibraryStore::Interface::Host;

use crate::Support::Shared::Scratch::Fn as Scratch;
