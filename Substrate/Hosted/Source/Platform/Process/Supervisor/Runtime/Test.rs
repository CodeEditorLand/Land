//! # Hosted::Platform::Process::Supervisor::Runtime::Test: Runtime unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Collecting_Sink` and `Echo_Command` build the shared
//!   fixtures and `Emit_Held_Law_Rows_For_Closed_Supervisor_Families` checks the
//!   closed Supervisor contract families.
//!
//! ## Limits
//!
//! - Tests spawn real short-lived children (`cmd`/`sh`); the supervisor table
//!   is process-wide and never evicts entries.

mod Collecting_Sink;

mod Echo_Command;

mod Stream_Correlated_Logs_And_Settle_Natural_Exit;

mod Stop_Terminates_Long_Running_Child;

mod Terminate_Child_On_Readiness_Failure;

mod Adopt_Active_Name_And_Refuse_Stopping_Name;

mod Settle_Spawn_Failure_Before_Start_Returns_Error;

mod Refuse_Restart_Worker_After_Deliberate_Stop;

mod Emit_Held_Law_Rows_For_Closed_Supervisor_Families;
