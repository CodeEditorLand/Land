//! # Tabular::Test::Table: the closed set of record tables
//!
//! ## Contract
//!
//! - Every table MUST be a `TableDefinition<'static, &'static str, &'static
//!   [u8]>` whose name is a non-empty compile-time constant matching the
//!   constant's identifier.
//! - Table names MUST be unique across the closed set.
//! - `MetadataKey` and `ClockKey` MUST name the keys those singletons use, and
//!   `Metadata_For(<Projection>)` MUST produce a distinct metadata key per
//!   projection.
//!
//! ## Limits
//!
//! - Covers the definition constants and metadata key helpers only; stored row
//!   encoding and migration behaviour are not exercised.
//! - The uniqueness gate is a runtime check over the declared list, not a
//!   compile-time duplicate-name check.
//!
//! Because: a renamed or duplicated table silently changes the stored format,
//! so the closed set is pinned by one explicit list.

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

use std::collections::BTreeSet;

use redb::TableHandle;
use Tabular::Table;

macro_rules! Table_Pairs {
	($($T:ident),* $(,)?) => {
		vec![$( (stringify!($T), Tabular::Table::$T) ),*]
	};
}

#[test]
fn Every_Table_Is_Typed_Named_And_Unique() {
	let Tables:Vec<(
		&str,
		redb::TableDefinition<'static, &'static str, &'static [u8]>,
	)> = Table_Pairs![
		Metadata,
		Source,
		Operation,
		Route,
		Obligation,
		Receipt,
		Claim,
		Artefact,
		Clock,
		Plan,
		Machine,
		Rail,
		Touch,
		Subscription,
		Constraint,
		Selection,
		Reduction,
		Error,
		Terminal,
		Need,
		Key,
		Check,
		Diagnostic,
		Reducer,
		Feature,
		Capability,
		Tree,
		Adapter,
		Candidate,
		Tool,
		Session,
		Turn,
		FactKind,
		Mined,
		Port,
		Step,
		Composition,
		Manifest,
		Command,
		Change,
		Condition,
		Proxy,
		Schema,
		Requirement,
		Channel,
		Consumer,
		Service,
		StateFamily,
		Event,
		State,
		Delta,
		Position,
		Env,
		Round,
		Reference,
		Decision,
		Substitution,
		Boundary,
		ExtensionPoint,
		Hook,
		Schedule,
		Connection,
		Commitlog,
		Freeze,
		Lock,
		View,
		Produced_By,
		Generation,
		Concept,
		Column,
		Filter,
		Listener,
		Index,
		Workaround,
		Placement,
		Extension,
		Keybinding,
		Menu,
		Require,
		Policy,
		Host,
		Host_Entry,
		Mechanism,
		Surface,
		Rule,
		Probe,
		Host_Contract,
		Host_Provider,
		Host_Override,
		Host_Substitution,
		Export,
		Dialect,
		Proposal,
		Reading,
		HostTemplate,
		S2Policy,
		Provider,
		Transition,
		ControlFlow,
		FlowProjection,
		S2Cell,
		S2Shape,
		S2Invocation,
		S2Sequence,
		S2Flow,
		S2Link,
	];

	assert_eq!(Tables.len(), 106);

	let mut Seen = BTreeSet::new();

	for (Expected, Table) in Tables {
		let Name = Table.name();

		assert_eq!(Name, Expected);

		assert!(!Name.is_empty());

		assert!(Seen.insert(Name.to_string()), "duplicate table name {Name}");
	}
}

#[test]
fn Metadata_And_Clock_Keys_Name_Their_Singleton_Tables() {
	assert_eq!(Table::MetadataKey, "Metadata");

	assert_eq!(Table::ClockKey, "Clock");

	assert_eq!(Table::Metadata.name(), Table::MetadataKey);

	assert_eq!(Table::Clock.name(), Table::ClockKey);
}

#[test]
fn Metadata_For_Is_Distinct_Per_Projection() {
	assert_eq!(Table::Metadata_For("errors"), "Metadata/errors");

	assert_eq!(Table::Metadata_For("routes"), "Metadata/routes");

	assert_ne!(Table::Metadata_For("errors"), Table::Metadata_For("routes"));

	assert_ne!(Table::Metadata_For("errors"), Table::MetadataKey);
}
