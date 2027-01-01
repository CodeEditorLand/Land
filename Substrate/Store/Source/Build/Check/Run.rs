//! # LibraryStore::Build::Check::Run: evaluate the built-in checks
//!
//! ## Contract
//!
//! - `Fn(<Store>) -> Result<Vec<Diagnostic>, String>`: evaluates every built-in
//!   check leaf in order from one shared `Family::Snapshot::Read_Scope` (or the
//!   active reducer transaction) and returns the diagnostics.
//! - `MUST` replace the diagnostics table only when the findings differ from
//!   the stored rows (mechanism: sorted comparison, then `Write_Diagnostics`).
//! - `MUST` leave the stored table untouched when the findings match.
//! - `MUST` open the store read-only once per run (except the diagnostics write
//!   commit) and preserve the leaf order and diagnostics byte-for-byte.
//!
//! ## Limits
//!
//! - Each check lives in its own leaf module; this file only orders the leaves
//!   and records the result.
//! - The evaluator set is derived from the concatenated leaf sources
//!   (`Sources::Const`), not from a hand-kept id list.

pub mod Family;

pub mod Key;

pub mod Model;

pub mod Boundary;

pub mod Evidence;

pub mod Procedure;

pub mod Consumer;

pub mod Sources;

/// Evaluate the built-in checks against the store and replace the diagnostics
/// table when the findings changed.
pub fn Fn(Store: &Path) -> Result<Vec<Diagnostic>, String> {
	// One read snapshot for every leaf: each family read primitive, the
	// diagnostics read and the evidence readers join this scope, so the run
	// opens the store read-only once. Inside a reducer transaction the reads
	// already join that transaction and the scope installs nothing.
	let Scope = crate::Foundation::Family::Snapshot::Read_Scope::Enter(Store)?;

	let mut Out: Vec<Diagnostic> = Vec::new();

	Out.extend(Family::Schema_Migration_Safe::Fn(Store)?);

	Out.extend(Family::Every_Reducer_Is_Isolated::Fn(Store)?);

	Out.extend(Model::View::Fn(Store)?);

	Out.extend(Model::Composition::Fn(Store)?);

	Out.extend(Model::Requirement::Fn(Store)?);

	Out.extend(Model::Projection_Tables::Fn(Store)?);

	Out.extend(Boundary::Every_Exit_Is_Modelled::Fn(Store)?);

	Out.extend(Model::Every_State_Enum_Is_Modelled::Fn(Store)?);

	Out.extend(Model::Every_Extension_Point_Is_Modelled::Fn(Store)?);

	Out.extend(Model::Keybinding::Fn(Store)?);

	Out.extend(Model::Every_State_Event_Is_Modelled::Fn(Store)?);

	Out.extend(Model::Every_Document_Event_Is_Modelled::Fn(Store)?);

	Out.extend(Model::Position::Fn(Store)?);

	Out.extend(Evidence::Every_Element_Publishes_And_Polls::Fn(Store)?);

	Out.extend(Model::Element_Changes_Projection_Current::Fn(Store)?);

	Out.extend(Family::Every_Family_Has_A_Reference::Fn(Store)?);

	Out.extend(Family::Every_Family_Is_Converted::Fn(Store)?);

	Out.extend(Family::Every_Family_Has_A_Digest::Fn(Store)?);

	Out.extend(Boundary::Boundary_Matches_Derive::Fn(Store)?);

	Out.extend(Evidence::Every_Landed_Edit_Is_A_Row::Fn(Store)?);

	Out.extend(Boundary::Every_Boundary_Names_A_Service::Fn(Store)?);

	Out.extend(Boundary::Every_Event_Names_A_StateFamily::Fn(Store)?);

	Out.extend(Family::Every_Schema_Has_A_Major::Fn(Store)?);

	Out.extend(Model::Projection_Honours_Selection::Fn(Store)?);

	Out.extend(Key::Every_Derived_Key_Has_An_Evaluator::Fn(Store)?);

	Out.extend(Boundary::Machine::Fn(Store)?);

	Out.extend(Family::Family_Consistent::Fn(Store)?);

	Out.extend(Family::Check_Consistent::Fn(Store)?);

	Out.extend(Family::Reducer_Consistent::Fn(Store)?);

	Out.extend(Family::Reducer_Acyclic::Fn(Store)?);

	Out.extend(Family::Connection::Fn(Store)?);

	Out.extend(Family::Every_Reducer_Has_A_Dispatcher::Fn(Store)?);

	Out.extend(Evidence::Candidate_Admitted_Has_Digests::Fn(Store)?);

	Out.extend(Evidence::Corpus_Redacted::Fn(Store)?);

	Out.extend(Evidence::Turn_Chain_Consistent::Fn(Store)?);

	Out.extend(Evidence::Every_Motif_Is_Claimed_Or_Decided::Fn(Store)?);

	Out.extend(Evidence::Mining_Replay::Fn(Store)?);

	Out.extend(Evidence::Every_Round_Names_Input_And_State::Fn(Store)?);

	Out.extend(Evidence::Every_Tool_Names_Tables::Fn(Store)?);

	Out.extend(Procedure::Every_Port_Has_A_Lifecycle::Fn(Store)?);

	Out.extend(Procedure::Procedure_Hooks::Fn(Store)?);

	Out.extend(Procedure::Every_Settled_Step_Has_A_Receipt::Fn(Store)?);

	Out.extend(Consumer::Consumer::Fn(Store)?);

	Out.extend(Consumer::Service_Dependents_Match_Consumers::Fn(Store)?);

	Out.extend(Consumer::Host::Fn(Store)?);

	Out.extend(Key::Key_Consistent::Fn(Store)?);

	Out.extend(Key::Every_Env_Key_Is_Read::Fn(Store)?);

	Out.extend(Key::Every_Read_Key_Is_Declared::Fn(Store)?);

	Out.extend(Key::Require_Current::Fn(Store)?);

	Out.extend(Procedure::Every_Stub_Route_Has_A_Decision::Fn(Store)?);

	Out.extend(Boundary::Every_Export_Has_A_Dialect::Fn(Store)?);

	// A check that found exactly what the table already holds writes nothing:
	// the commit is the expensive half of this command on a real store, and the
	// common case is a store that is already current. The stored rows are read
	// in key order, so the comparison is against the same order.
	let mut Wanted = Out.clone();

	Wanted.sort_by(|A, B| A.Key().cmp(&B.Key()));

	let Current = S!(Read_Diagnostics(Store) |> Default);

	// Drop the read snapshot before the diagnostics write opens a transaction.
	drop(Scope);

	match Current == Wanted {
		true => {},

		false => {
			Write_Diagnostics(Store, &Out)?;
		},
	}

	Ok(Out)
}

use std::path::Path;

use super::{
	Diagnostic::CheckDiagnostic as Diagnostic,
	Read_Diagnostics::Fn as Read_Diagnostics,
	Write_Diagnostics::Fn as Write_Diagnostics,
};
