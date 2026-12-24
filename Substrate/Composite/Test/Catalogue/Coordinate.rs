//! # Composite::Test::Catalogue::Coordinate: categorized test leaves
//!
//! Schema index: declares the test leaves under `Coordinate/`; each leaf owns
//! one test.

#[path = "Coordinate/Coordinate_Text_Parse_Join_Parent_And_Prefix.rs"]
pub mod Coordinate_Text_Parse_Join_Parent_And_Prefix;

#[path = "Coordinate/Coordinate_Validate_Refuses_Empty_Slash_And_Line_Breaks.rs"]
pub mod Coordinate_Validate_Refuses_Empty_Slash_And_Line_Breaks;

#[path = "Coordinate/Delta_Between_And_Reverse.rs"]
pub mod Delta_Between_And_Reverse;
