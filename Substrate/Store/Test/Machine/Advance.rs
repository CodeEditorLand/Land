//! # LibraryStore::Test::Machine::Advance: the pure `(state, event) -> state` reducer
//!
//! ## Contract
//!
//! - `Machine::Advance::Fn` MUST return the `To` state of the declared
//!   transition for the named machine, state and event.
//! - An event with no transition from the current state MUST be refused naming
//!   the machine, state and event (mechanism: `Result`).
//! - A row of another machine MUST NOT fire for the queried machine.
//!
//! ## Limits
//!
//! - Pure lookup over explicit fixture rows; no store is opened and the
//!   authored `Defaults()` table is not exercised here.

#[path = "Advance/A_Declared_Transition_Advances_From_State_On_Event.rs"]
pub mod A_Declared_Transition_Advances_From_State_On_Event;

#[path = "Advance/An_Event_With_No_Transition_Is_Refused_By_Name.rs"]
pub mod An_Event_With_No_Transition_Is_Refused_By_Name;

#[path = "Advance/Rows_Of_Another_Machine_Do_Not_Fire.rs"]
pub mod Rows_Of_Another_Machine_Do_Not_Fire;
