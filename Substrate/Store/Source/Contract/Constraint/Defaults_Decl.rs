//! # LibraryStore::Contract::Constraint::Defaults_Decl: the authored default constraints for the active desktop build

/// The authored default constraints for the active desktop build.
pub(super) fn Fn() -> Vec<Type> {
	vec![Type {
		ID: String::from("Active"),

		Host: String::from("Desktop"),

		Required: vec![
			String::from("CommandRelay"),
			String::from("Window"),
			String::from("DocumentService"),
		],

		Forbidden: Vec::new(),
	}]
}

use super::*;
