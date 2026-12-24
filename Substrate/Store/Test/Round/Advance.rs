//! # LibraryStore::Test::Round::Advance: round settling and in-place value changes
//!
//! ## Contract
//!
//! - `Round::Advance::Fn(<Store>)` MUST settle when a round sees no content
//!   change and MUST NOT settle after an in-place value change; the next round
//!   with no change MUST settle again.
//!
//! ## Limits
//!
//! - Scratch fixtures only; concurrent writers and rounds beyond four are not
//!   covered.
//! - Only `Rail` rows are changed between rounds.

#[path = "Advance/a_round_settles_when_no_content_changes.rs"]
pub mod a_round_settles_when_no_content_changes;

#[path = "Advance/a_round_sees_an_in_place_value_change.rs"]
pub mod a_round_sees_an_in_place_value_change;
