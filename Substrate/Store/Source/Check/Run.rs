//! # LibraryStore::Check::Run: evaluate the built-in checks
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: evaluates every built-in
//!   check leaf in order and returns the diagnostics.
//! - `MUST` replace the diagnostics table only when the findings differ from
//!   the stored rows (mechanism: sorted comparison, then `Write_Diagnostics`).
//! - `MUST` leave the stored table untouched when the findings match.
//!
//! ## Limits
//!
//! - Each check lives in its own leaf module; this file only orders the leaves
//!   and records the result.
//! - The evaluator set is derived from the concatenated leaf sources
//!   (`Sources`), not from a hand-kept id list.

use std::path::Path;

use super::{Diagnostic, Read_Diagnostics, Write_Diagnostics};

pub mod Schema_Migration_Safe;

pub mod Every_Reducer_Is_Isolated;

pub mod View;

pub mod Composition;

pub mod Requirement;

pub mod Projection_Tables;

pub mod Every_Exit_Is_Modelled;

pub mod Every_State_Enum_Is_Modelled;

pub mod Every_Extension_Point_Is_Modelled;

pub mod Keybinding;

pub mod Every_State_Event_Is_Modelled;

pub mod Every_Document_Event_Is_Modelled;

pub mod Position;

pub mod Every_Element_Publishes_And_Polls;

pub mod Element_Changes_Projection_Current;

pub mod Every_Family_Has_A_Reference;

pub mod Every_Family_Is_Converted;

pub mod Every_Family_Has_A_Digest;

pub mod Boundary_Matches_Derive;

pub mod Every_Landed_Edit_Is_A_Row;

pub mod Every_Boundary_Names_A_Service;

pub mod Every_Event_Names_A_StateFamily;

pub mod Every_Schema_Has_A_Major;

pub mod Projection_Honours_Selection;

pub mod Every_Derived_Key_Has_An_Evaluator;

pub mod Machine;

pub mod Family_Consistent;

pub mod Check_Consistent;

pub mod Reducer_Consistent;

pub mod Reducer_Acyclic;

pub mod Connection;

pub mod Every_Reducer_Has_A_Dispatcher;

pub mod Candidate_Admitted_Has_Digests;

pub mod Corpus_Redacted;

pub mod Turn_Chain_Consistent;

pub mod Every_Motif_Is_Claimed_Or_Decided;

pub mod Mining_Replay;

pub mod Every_Round_Names_Input_And_State;

pub mod Every_Tool_Names_Tables;

pub mod Every_Port_Has_A_Lifecycle;

pub mod Procedure_Hooks;

pub mod Every_Settled_Step_Has_A_Receipt;

pub mod Consumer;

pub mod Service_Dependents_Match_Consumers;

pub mod Host;

pub mod Key_Consistent;

pub mod Every_Env_Key_Is_Read;

pub mod Every_Read_Key_Is_Declared;

pub mod Require_Current;

pub mod Every_Stub_Route_Has_A_Decision;

pub mod Every_Export_Has_A_Dialect;

/// Every source of the check: `Check.rs` and every leaf, concatenated so
/// `Check::Evaluators` can derive the evaluated ids from the emitted literals.
pub const Sources:&str = concat!(
	include_str!("../Check.rs"),
	include_str!("Run/Schema_Migration_Safe.rs"),
	include_str!("Run/Every_Reducer_Is_Isolated.rs"),
	include_str!("Run/View.rs"),
	include_str!("Run/Composition.rs"),
	include_str!("Run/Requirement.rs"),
	include_str!("Run/Projection_Tables.rs"),
	include_str!("Run/Every_Exit_Is_Modelled.rs"),
	include_str!("Run/Every_State_Enum_Is_Modelled.rs"),
	include_str!("Run/Every_Extension_Point_Is_Modelled.rs"),
	include_str!("Run/Keybinding.rs"),
	include_str!("Run/Every_State_Event_Is_Modelled.rs"),
	include_str!("Run/Every_Document_Event_Is_Modelled.rs"),
	include_str!("Run/Position.rs"),
	include_str!("Run/Every_Element_Publishes_And_Polls.rs"),
	include_str!("Run/Element_Changes_Projection_Current.rs"),
	include_str!("Run/Every_Family_Has_A_Reference.rs"),
	include_str!("Run/Every_Family_Is_Converted.rs"),
	include_str!("Run/Every_Family_Has_A_Digest.rs"),
	include_str!("Run/Boundary_Matches_Derive.rs"),
	include_str!("Run/Every_Landed_Edit_Is_A_Row.rs"),
	include_str!("Run/Every_Boundary_Names_A_Service.rs"),
	include_str!("Run/Every_Event_Names_A_StateFamily.rs"),
	include_str!("Run/Every_Schema_Has_A_Major.rs"),
	include_str!("Run/Projection_Honours_Selection.rs"),
	include_str!("Run/Every_Derived_Key_Has_An_Evaluator.rs"),
	include_str!("Run/Machine.rs"),
	include_str!("Run/Family_Consistent.rs"),
	include_str!("Run/Check_Consistent.rs"),
	include_str!("Run/Reducer_Consistent.rs"),
	include_str!("Run/Reducer_Acyclic.rs"),
	include_str!("Run/Connection.rs"),
	include_str!("Run/Every_Reducer_Has_A_Dispatcher.rs"),
	include_str!("Run/Candidate_Admitted_Has_Digests.rs"),
	include_str!("Run/Corpus_Redacted.rs"),
	include_str!("Run/Turn_Chain_Consistent.rs"),
	include_str!("Run/Every_Motif_Is_Claimed_Or_Decided.rs"),
	include_str!("Run/Mining_Replay.rs"),
	include_str!("Run/Every_Round_Names_Input_And_State.rs"),
	include_str!("Run/Every_Tool_Names_Tables.rs"),
	include_str!("Run/Every_Port_Has_A_Lifecycle.rs"),
	include_str!("Run/Procedure_Hooks.rs"),
	include_str!("Run/Every_Settled_Step_Has_A_Receipt.rs"),
	include_str!("Run/Consumer.rs"),
	include_str!("Run/Service_Dependents_Match_Consumers.rs"),
	include_str!("Run/Host.rs"),
	include_str!("Run/Key_Consistent.rs"),
	include_str!("Run/Every_Env_Key_Is_Read.rs"),
	include_str!("Run/Every_Read_Key_Is_Declared.rs"),
	include_str!("Run/Require_Current.rs"),
	include_str!("Run/Every_Stub_Route_Has_A_Decision.rs"),
	include_str!("Run/Every_Export_Has_A_Dialect.rs"),
);

/// Evaluate the built-in checks against the store and replace the diagnostics
/// table when the findings changed.
pub fn Fn(Store:&Path) -> Result<Vec<Diagnostic>, String> {
	let mut Out:Vec<Diagnostic> = Vec::new();

	Out.extend(Schema_Migration_Safe::Fn(Store)?);

	Out.extend(Every_Reducer_Is_Isolated::Fn(Store)?);

	Out.extend(View::Fn(Store)?);

	Out.extend(Composition::Fn(Store)?);

	Out.extend(Requirement::Fn(Store)?);

	Out.extend(Projection_Tables::Fn(Store)?);

	Out.extend(Every_Exit_Is_Modelled::Fn(Store)?);

	Out.extend(Every_State_Enum_Is_Modelled::Fn(Store)?);

	Out.extend(Every_Extension_Point_Is_Modelled::Fn(Store)?);

	Out.extend(Keybinding::Fn(Store)?);

	Out.extend(Every_State_Event_Is_Modelled::Fn(Store)?);

	Out.extend(Every_Document_Event_Is_Modelled::Fn(Store)?);

	Out.extend(Position::Fn(Store)?);

	Out.extend(Every_Element_Publishes_And_Polls::Fn(Store)?);

	Out.extend(Element_Changes_Projection_Current::Fn(Store)?);

	Out.extend(Every_Family_Has_A_Reference::Fn(Store)?);

	Out.extend(Every_Family_Is_Converted::Fn(Store)?);

	Out.extend(Every_Family_Has_A_Digest::Fn(Store)?);

	Out.extend(Boundary_Matches_Derive::Fn(Store)?);

	Out.extend(Every_Landed_Edit_Is_A_Row::Fn(Store)?);

	Out.extend(Every_Boundary_Names_A_Service::Fn(Store)?);

	Out.extend(Every_Event_Names_A_StateFamily::Fn(Store)?);

	Out.extend(Every_Schema_Has_A_Major::Fn(Store)?);

	Out.extend(Projection_Honours_Selection::Fn(Store)?);

	Out.extend(Every_Derived_Key_Has_An_Evaluator::Fn(Store)?);

	Out.extend(Machine::Fn(Store)?);

	Out.extend(Family_Consistent::Fn(Store)?);

	Out.extend(Check_Consistent::Fn(Store)?);

	Out.extend(Reducer_Consistent::Fn(Store)?);

	Out.extend(Reducer_Acyclic::Fn(Store)?);

	Out.extend(Connection::Fn(Store)?);

	Out.extend(Every_Reducer_Has_A_Dispatcher::Fn(Store)?);

	Out.extend(Candidate_Admitted_Has_Digests::Fn(Store)?);

	Out.extend(Corpus_Redacted::Fn(Store)?);

	Out.extend(Turn_Chain_Consistent::Fn(Store)?);

	Out.extend(Every_Motif_Is_Claimed_Or_Decided::Fn(Store)?);

	Out.extend(Mining_Replay::Fn(Store)?);

	Out.extend(Every_Round_Names_Input_And_State::Fn(Store)?);

	Out.extend(Every_Tool_Names_Tables::Fn(Store)?);

	Out.extend(Every_Port_Has_A_Lifecycle::Fn(Store)?);

	Out.extend(Procedure_Hooks::Fn(Store)?);

	Out.extend(Every_Settled_Step_Has_A_Receipt::Fn(Store)?);

	Out.extend(Consumer::Fn(Store)?);

	Out.extend(Service_Dependents_Match_Consumers::Fn(Store)?);

	Out.extend(Host::Fn(Store)?);

	Out.extend(Key_Consistent::Fn(Store)?);

	Out.extend(Every_Env_Key_Is_Read::Fn(Store)?);

	Out.extend(Every_Read_Key_Is_Declared::Fn(Store)?);

	Out.extend(Require_Current::Fn(Store)?);

	Out.extend(Every_Stub_Route_Has_A_Decision::Fn(Store)?);

	Out.extend(Every_Export_Has_A_Dialect::Fn(Store)?);

	// A check that found exactly what the table already holds writes nothing:
	// the commit is the expensive half of this command on a real store, and the
	// common case is a store that is already current. The stored rows are read
	// in key order, so the comparison is against the same order.
	let mut Wanted = Out.clone();

	Wanted.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let Current = S!(Read_Diagnostics(Store) |> Default);

	match Current == Wanted {
		true => {},

		false => {
			Write_Diagnostics(Store, &Out)?;
		},
	}

	Ok(Out)
}
