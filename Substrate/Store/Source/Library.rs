//! # Store: the store's schema and the readiness an Element polls with
//!
//! ## Contract
//!
//! - `Poll` MUST open the store read-only; a write from a poll MUST be refused.
//! - `Claim`/`Need`/`Publish`/`Ask` MUST be the readiness records every Element
//!   agrees on.
//! - The store MUST sit below the Elements; Maintain keeps the verbs (Publish,
//!   Ask, Claim, Tick).
//!
//! ## Limits
//!
//! - An Element asks whether it can run; it does not own the write path.
//! - Generic table mechanics are owned by `Tabular`; Store owns the concrete
//!   family composition.

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

#[macro_use]
pub mod Template;

/// The parser tree and the dispatch.
pub mod CLI;

#[macro_use]
pub mod Family;

pub mod Ask;

pub mod Vocabulary;

pub mod Change;

pub mod Channel;

pub mod Discard;

pub mod Command;

pub mod Condition;

pub mod Boundary;

pub mod Capability;

pub mod Tree;

pub mod Adapter;

pub mod Candidate;

pub mod Tool;

pub mod Session;

pub mod Turn;

pub mod FactKind;

pub mod Mined;

pub mod Port;

pub mod Step;

pub mod Procedure;

pub mod Host;

pub mod Export;

pub mod Dialect;

pub mod Proposal;

pub mod Reading;

pub mod Hook;

pub mod Schedule;

pub mod Connection;

pub mod Commitlog;

pub mod Migration;

pub mod Freeze;

pub mod Lock;

pub mod View;

pub mod ProducedBy;

pub mod Concept;

pub mod Column;

pub mod Filter;

pub mod Listener;

pub mod Index;

pub mod Fanout;

pub mod Stream;

pub mod Consumer;

pub mod Cascade;

pub mod Check;

pub mod Claim;

pub mod Composition;

pub mod Constraint;

pub mod Feature;

pub mod Keybinding;

pub mod Key;

pub mod Error;

pub mod Event;

pub mod StateFamily;

pub mod State;

pub mod Substitution;

pub mod Decision;

pub mod Delta;

pub mod Derived;

pub mod Position;

pub mod Extension;

pub mod Workaround;

pub mod Obligation;

pub mod Witness;

pub mod Placement;

pub mod ExtensionPoint;

pub mod Env;

pub mod Require;

pub mod Policy;

pub mod Round;

pub mod Reference;

pub mod Replay;

pub mod Need;

pub mod Terminal;

pub mod Eval;

pub mod Emit;

pub mod Generation;

pub mod Machine;

pub mod Menu;

pub mod Manifest;

pub mod Model;

pub mod Plan;

pub mod Poll;

pub mod Junction;

pub mod Projector;

pub mod Verifier;

pub mod Proxy;

pub mod Publish;

pub mod Receipt;

pub mod Reducer;

pub mod Reduction;

pub mod Rail;

#[cfg(feature = "Query")]
pub mod Query;

pub mod Requirement;

pub mod Route;

pub mod Spec;

pub mod Schema;

pub mod Selection;

pub mod Service;

pub mod Subscription;

pub mod Snapshot;

pub mod Mechanism;

pub mod Surface;

pub mod Rule;

pub mod Probe;

pub mod Seal;

pub mod Provider;

pub mod Transition;

pub mod ControlFlow;

pub mod FlowProjection;

pub mod S2;

pub mod Join;

#[cfg(test)]
mod Uri_Value_Test {
	/// The decoded path for one JSON value.
	fn Decode(Value:&serde_json::Value) -> String { S!(Uri_Value(Value)) }

	/// The decoded path for one URL or path string.
	fn Text(Value:&str) -> String {
		Decode(&serde_json::Value::String(Value.to_string()))
	}

	/// The native expectation for a POSIX-rooted URL path.
	fn Rooted(Path:&str) -> String {
		match cfg!(windows) {
			true => format!("\\{}", Path.replace('/', "\\")),

			false => format!("/{Path}"),
		}
	}

	/// The native expectation for a drive-letter URL path.
	fn Driven(Path:&str) -> String {
		match cfg!(windows) {
			true => Path.replace('/', "\\"),

			false => format!("/{Path}"),
		}
	}

	#[test]
	fn uri_value_decodes_file_urls_to_native_paths() {
		assert_eq!(Text("file:///home/user/a%20b"), Rooted("home/user/a b"));

		assert_eq!(Text("file:///C:/Users/x/a%20b"), Driven("C:/Users/x/a b"));

		assert_eq!(Text("file://localhost/home/user/x"), Rooted("home/user/x"));

		assert_eq!(Text("file:///C:/Users/x?q=1#frag"), Driven("C:/Users/x"));

		assert_eq!(Text("/home/user/a%20b"), "/home/user/a%20b");

		assert_eq!(Text("untitled:foo"), "untitled:foo");

		assert_eq!(Text("vscode-file://foo/bar"), "vscode-file://foo/bar");

		assert_eq!(
			Decode(&serde_json::json!({ "uri": "file:///C:/Users/x" })),
			Driven("C:/Users/x")
		);
	}
}
