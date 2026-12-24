//! # Connective::Test::Cfg::Flags: categorized test leaves
//!
//! Schema index: declares the test leaves under `Flags/`; each leaf owns one
//! test.

#[path = "Flags/Merge_Overrides_Flags_And_Keeps_Others.rs"]
pub mod Merge_Overrides_Flags_And_Keeps_Others;

#[path = "Flags/Names_Are_Sorted.rs"]
pub mod Names_Are_Sorted;

#[path = "Flags/Remove_Drops_A_Flag.rs"]
pub mod Remove_Drops_A_Flag;

#[path = "Flags/Queries_Report_Presence_And_Values.rs"]
pub mod Queries_Report_Presence_And_Values;

#[path = "Flags/Digest_Tracks_Flag_Changes.rs"]
pub mod Digest_Tracks_Flag_Changes;
