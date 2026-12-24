//! # Composite::Test::Round::Round: categorized test leaves
//!
//! Schema index: declares the test leaves under `Round/`; each leaf owns one
//! test.

#[path = "Round/Material_Text_Round_Trips.rs"]
pub mod Material_Text_Round_Trips;

#[path = "Round/Assembly_Text_Round_Trips.rs"]
pub mod Assembly_Text_Round_Trips;

#[path = "Round/Coordinate_Parses_And_Joins.rs"]
pub mod Coordinate_Parses_And_Joins;

#[path = "Round/Delta_Reverses_And_Reports_Change.rs"]
pub mod Delta_Reverses_And_Reports_Change;

#[path = "Round/Seal_Folds_And_Verifies.rs"]
pub mod Seal_Folds_And_Verifies;

#[path = "Round/Levels_Count_Depth.rs"]
pub mod Levels_Count_Depth;
