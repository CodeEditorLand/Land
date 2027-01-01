//! # LibraryStore::Build::Check::Run::Sources: every check source concatenated
//!
//! ## Limits
//!
//! - Text concatenation for `Check::Evaluators`; not a parse.

/// Every source of the check: `Check.rs`, `Defaults_Decl.rs` and every leaf,
/// concatenated so `Check::Evaluators` can derive the evaluated ids from the
/// emitted literals.
pub const Const:&str = concat!(
	include_str!("../../Check.rs"),

	include_str!("../Defaults_Decl.rs"),

	include_str!("Family/Schema_Migration_Safe.rs"),

	include_str!("Family/Every_Reducer_Is_Isolated.rs"),

	include_str!("Model/View.rs"),

	include_str!("Model/Composition.rs"),

	include_str!("Model/Requirement.rs"),

	include_str!("Model/Projection_Tables.rs"),

	include_str!("Boundary/Every_Exit_Is_Modelled.rs"),

	include_str!("Model/Every_State_Enum_Is_Modelled.rs"),

	include_str!("Model/Every_Extension_Point_Is_Modelled.rs"),

	include_str!("Model/Keybinding.rs"),

	include_str!("Model/Every_State_Event_Is_Modelled.rs"),

	include_str!("Model/Every_Document_Event_Is_Modelled.rs"),

	include_str!("Model/Position.rs"),

	include_str!("Evidence/Every_Element_Publishes_And_Polls.rs"),

	include_str!("Model/Element_Changes_Projection_Current.rs"),

	include_str!("Family/Every_Family_Has_A_Reference.rs"),

	include_str!("Family/Every_Family_Is_Converted.rs"),

	include_str!("Family/Every_Family_Has_A_Digest.rs"),

	include_str!("Boundary/Boundary_Matches_Derive.rs"),

	include_str!("Evidence/Every_Landed_Edit_Is_A_Row.rs"),

	include_str!("Boundary/Every_Boundary_Names_A_Service.rs"),

	include_str!("Boundary/Every_Event_Names_A_StateFamily.rs"),

	include_str!("Family/Every_Schema_Has_A_Major.rs"),

	include_str!("Model/Projection_Honours_Selection.rs"),

	include_str!("Key/Every_Derived_Key_Has_An_Evaluator.rs"),

	include_str!("Boundary/Machine.rs"),

	include_str!("Family/Family_Consistent.rs"),

	include_str!("Family/Check_Consistent.rs"),

	include_str!("Family/Reducer_Consistent.rs"),

	include_str!("Family/Reducer_Acyclic.rs"),

	include_str!("Family/Connection.rs"),

	include_str!("Family/Every_Reducer_Has_A_Dispatcher.rs"),

	include_str!("Evidence/Candidate_Admitted_Has_Digests.rs"),

	include_str!("Evidence/Corpus_Redacted.rs"),

	include_str!("Evidence/Turn_Chain_Consistent.rs"),

	include_str!("Evidence/Every_Motif_Is_Claimed_Or_Decided.rs"),

	include_str!("Evidence/Mining_Replay.rs"),

	include_str!("Evidence/Every_Round_Names_Input_And_State.rs"),

	include_str!("Evidence/Every_Tool_Names_Tables.rs"),

	include_str!("Procedure/Every_Port_Has_A_Lifecycle.rs"),

	include_str!("Procedure/Procedure_Hooks.rs"),

	include_str!("Procedure/Every_Settled_Step_Has_A_Receipt.rs"),

	include_str!("Consumer/Consumer.rs"),

	include_str!("Consumer/Service_Dependents_Match_Consumers.rs"),

	include_str!("Consumer/Host.rs"),

	include_str!("Key/Key_Consistent.rs"),

	include_str!("Key/Every_Env_Key_Is_Read.rs"),

	include_str!("Key/Every_Read_Key_Is_Declared.rs"),

	include_str!("Key/Require_Current.rs"),

	include_str!("Procedure/Every_Stub_Route_Has_A_Decision.rs"),

	include_str!("Boundary/Every_Export_Has_A_Dialect.rs"),
);
