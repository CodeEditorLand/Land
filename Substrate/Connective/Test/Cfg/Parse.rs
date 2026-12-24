//! # Connective::Test::Cfg::Parse: categorized test leaves
//!
//! Schema index: declares the test leaves under `Parse/`; each leaf owns one
//! test.

#[path = "Parse/Cfg_Text_Round_Trips.rs"]
pub mod Cfg_Text_Round_Trips;

#[path = "Parse/Check_Lines_Parse_Back_To_Bare_Flags.rs"]
pub mod Check_Lines_Parse_Back_To_Bare_Flags;

#[path = "Parse/Validate_Refuses_Line_Breaks.rs"]
pub mod Validate_Refuses_Line_Breaks;

#[path = "Parse/From_Names_Builds_Bare_Flags.rs"]
pub mod From_Names_Builds_Bare_Flags;
