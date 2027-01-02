//! # LibraryStore::Workflow::Port::Defaults_Decl: the lifecycle ports of the assembly, export and inference operating procedures

/// The lifecycle ports of the assembly, export and inference operating
/// procedures.
pub(super) fn Fn() -> Vec<Type> {
	vec![
		Type {
			ID: String::from("Procedure/Assembly"),

			Hooks: vec![
				String::from("begin"),
				String::from("derive"),
				String::from("gate"),
				String::from("measure"),
				String::from("apply"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract: String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle: String::from("Procedure/Assembly"),
		},
		Type {
			ID: String::from("Procedure/Export"),

			Hooks: vec![
				String::from("resolve"),
				String::from("derive"),
				String::from("compile"),
				String::from("stage"),
				String::from("build"),
				String::from("package"),
				String::from("verify"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract: String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle: String::from("Procedure/Export"),
		},
		Type {
			ID: String::from("Procedure/Infer"),

			Hooks: vec![
				String::from("scan"),
				String::from("parse"),
				String::from("extract"),
				String::from("lower"),
				String::from("project"),
				String::from("verify"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract: String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle: String::from("Procedure/Infer"),
		},
		Type {
			ID: String::from("Procedure/Substitute"),

			Hooks: vec![
				String::from("resolve"),
				String::from("contract"),
				String::from("lower"),
				String::from("wire"),
				String::from("verify"),
				String::from("settle"),
				String::from("retire"),
			],

			Contract: String::from(
				"a hook is an event; the state machine attached to the port \
				 owns the transitions, the port never changes",
			),

			Lifecycle: String::from("Procedure/Substitute"),
		},
	]
}

use super::*;
