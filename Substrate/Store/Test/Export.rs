//! # LibraryStore::Test::Export: the export procedure's port row, lifecycle and step family
//!
//! ## Contract
//!
//! - The `Procedure/Export` port MUST declare its nine hooks in order and
//!   derive a lifecycle that loops from `settle` back to `resolve` and reaches
//!   `Retired` on `retire` from every live state; `Procedure/Assembly` MUST
//!   keep its seven hooks.
//! - `Step::Write` MUST refuse an empty `ID`, `Profile` or `Procedure` and an
//!   unknown or empty `Outcome`, naming the outcome (mechanism: `Result`); a
//!   valid step MUST round-trip and pass `Step::Consistent`.
//! - `Procedure::Plan` MUST emit one `Pending` step per non-retire hook with
//!   distinct 64-hex digests, MUST have a deterministic, profile-sensitive
//!   `Plan_Digest`, and MUST refuse an empty profile or a retire-only port
//!   (mechanism: `Result`).
//! - `Procedure::Advance` MUST move `Pending -> Ran -> Settled` or `Refused`,
//!   MUST require a digest for `Ran`/`Settled`, and MUST refuse an unknown
//!   hook, invalid outcome or non-pending transition (mechanism: `Result`).
//! - `Procedure::Receipt` MUST require a settled non-empty plan and derive its
//!   fields; `Procedure::Settle` MUST require `Ran` steps, a receipt id and
//!   hook-prefixed step ids (mechanism: `Result`).
//! - `Every_Settled_Step_Has_A_Receipt` MUST diagnose a settled plan without
//!   its receipt and pass once the receipt is written.
//!
//! ## Limits
//!
//! - Only `Procedure/Export` with the fixed `debug-mountain`/`input-abc`
//!   fixture is exercised; other procedure ports and profiles are not covered.
//! - The check test requires capability, composition, route and selection rows
//!   in its scratch store.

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

mod Support;

#[path = "Export/the_export_port_declares_its_hooks_and_chains_its_lifecycle.rs"]
pub mod the_export_port_declares_its_hooks_and_chains_its_lifecycle;

#[path = "Export/the_assembly_port_is_unchanged.rs"]
pub mod the_assembly_port_is_unchanged;

#[path = "Export/an_export_step_round_trips_through_a_scratch_store.rs"]
pub mod an_export_step_round_trips_through_a_scratch_store;

#[path = "Export/an_export_step_refuses_an_empty_id_or_profile.rs"]
pub mod an_export_step_refuses_an_empty_id_or_profile;

#[path = "Export/an_export_step_refuses_an_unknown_outcome_by_name.rs"]
pub mod an_export_step_refuses_an_unknown_outcome_by_name;

#[path = "Export/export_consistent_passes_on_a_scratch_store.rs"]
pub mod export_consistent_passes_on_a_scratch_store;

#[path = "Export/plan_derives_one_pending_step_per_export_hook_in_order.rs"]
pub mod plan_derives_one_pending_step_per_export_hook_in_order;

#[path = "Export/plan_digest_is_deterministic_and_profile_sensitive.rs"]
pub mod plan_digest_is_deterministic_and_profile_sensitive;

#[path = "Export/plan_refuses_an_empty_profile_and_a_retire_only_port.rs"]
pub mod plan_refuses_an_empty_profile_and_a_retire_only_port;

#[path = "Export/export_write_accepts_planned_rows_in_a_scratch_store.rs"]
pub mod export_write_accepts_planned_rows_in_a_scratch_store;

#[path = "Export/advance_moves_pending_to_ran_and_records_its_evidence.rs"]
pub mod advance_moves_pending_to_ran_and_records_its_evidence;

#[path = "Export/advance_moves_ran_to_settled.rs"]
pub mod advance_moves_ran_to_settled;

#[path = "Export/advance_refuses_an_unknown_hook_by_name.rs"]
pub mod advance_refuses_an_unknown_hook_by_name;

#[path = "Export/advance_refuses_an_invalid_outcome_by_name.rs"]
pub mod advance_refuses_an_invalid_outcome_by_name;

#[path = "Export/advance_refuses_a_step_that_is_not_pending.rs"]
pub mod advance_refuses_a_step_that_is_not_pending;

#[path = "Export/advance_refuses_an_empty_digest_on_ran_or_settled.rs"]
pub mod advance_refuses_an_empty_digest_on_ran_or_settled;

#[path = "Export/advance_accepts_refused_from_pending_without_a_digest.rs"]
pub mod advance_accepts_refused_from_pending_without_a_digest;

#[path = "Export/handlers_equal_the_non_retire_hooks_of_the_export_port_in_order.rs"]
pub mod handlers_equal_the_non_retire_hooks_of_the_export_port_in_order;

#[path = "Export/receipt_derives_from_all_eight_settled_steps.rs"]
pub mod receipt_derives_from_all_eight_settled_steps;

#[path = "Export/receipt_refuses_an_empty_plan.rs"]
pub mod receipt_refuses_an_empty_plan;

#[path = "Export/receipt_refuses_a_pending_or_ran_step_by_name.rs"]
pub mod receipt_refuses_a_pending_or_ran_step_by_name;

#[path = "Export/the_settled_receipt_check_diagnoses_a_missing_receipt_and_passes_with_it.rs"]
pub mod the_settled_receipt_check_diagnoses_a_missing_receipt_and_passes_with_it;

#[path = "Export/settle_moves_all_eight_ran_steps_to_settled_with_the_receipt_id.rs"]
pub mod settle_moves_all_eight_ran_steps_to_settled_with_the_receipt_id;

#[path = "Export/settle_refuses_an_empty_plan.rs"]
pub mod settle_refuses_an_empty_plan;

#[path = "Export/settle_refuses_a_pending_step_by_name.rs"]
pub mod settle_refuses_a_pending_step_by_name;

#[path = "Export/settle_refuses_a_refused_step_by_name.rs"]
pub mod settle_refuses_a_refused_step_by_name;

#[path = "Export/settle_refuses_an_empty_receipt_id.rs"]
pub mod settle_refuses_an_empty_receipt_id;

#[path = "Export/settle_refuses_a_step_id_without_the_export_prefix.rs"]
pub mod settle_refuses_a_step_id_without_the_export_prefix;
