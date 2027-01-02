//! # LibraryStore::Interface::Host::Declaration::Contract::Ports: the host-neutral ports the core and the templates may call

/// The host-neutral ports the core and the templates may call.
pub const Const: &[&str] = &[
	"Invoke",
	"OpenWindow",
	"ReadFile",
	"WriteFile",
	"ShowDialog",
	"Clipboard",
	"Emit",
	"Listen",
	"Path",
	"Env",
	"Exit",
];

use super::*;
