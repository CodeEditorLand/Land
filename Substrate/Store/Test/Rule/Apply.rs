//! # LibraryStore::Test::Rule::Apply: the fixed-point rule fold, idempotence and refusal
//!
//! ## Contract
//!
//! - `Rule::Apply::Fn(<Existing>, <Rules>, <Budget>)` MUST derive rails for
//!   `All`, `Any`, `Not`, `Implies` and `Unless`, MUST be idempotent, and MUST
//!   refuse an absent input or a cycle exceeding `<Budget>` (mechanism:
//!   `Result`).
//!
//! ## Limits
//!
//! - The fold uses a fixed budget of 4 and two seed rails; larger graphs and
//!   budget boundaries are not covered.
//! - Refusals are checked for the named rail or phrase, not exact wording
//!   except where asserted.

#[path = "Apply/Apply_Derives_Every_Kind_And_Is_Idempotent.rs"]
pub mod Apply_Derives_Every_Kind_And_Is_Idempotent;

#[path = "Apply/An_Absent_Input_Refuses_By_Name.rs"]
pub mod An_Absent_Input_Refuses_By_Name;

#[path = "Apply/A_Cycle_Is_Refused_By_The_Budget.rs"]
pub mod A_Cycle_Is_Refused_By_The_Budget;
