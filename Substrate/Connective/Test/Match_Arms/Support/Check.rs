//! # Connective::Test::Match_Arms::Support::Check: categorized fixture leaves
//!
//! Schema index: declares the helper leaves under `Check/`; each leaf owns one
//! fixture.

#[path = "Check/CheckSource.rs"]
pub mod CheckSource;

#[path = "Check/CollectTables.rs"]
pub mod CollectTables;

#[path = "Check/CollectRows.rs"]
pub mod CollectRows;

#[path = "Check/CollectHandWrittenArms.rs"]
pub mod CollectHandWrittenArms;

#[path = "Check/AtArrow.rs"]
pub mod AtArrow;

#[path = "Check/FindTopLevel.rs"]
pub mod FindTopLevel;

#[path = "Check/SplitTopLevel.rs"]
pub mod SplitTopLevel;

#[path = "Check/MatchingClose.rs"]
pub mod MatchingClose;
