//! # Connective::Test::Build::Parse: categorized test leaves
//!
//! Schema index: declares the test leaves under `Parse/`; each leaf owns one
//! test.

#[path = "Parse/Text_Parse_And_Digest_Round_Trip.rs"]
pub mod Text_Parse_And_Digest_Round_Trip;

#[path = "Parse/Parse_Skips_Blank_Lines_And_Trims_Surrounding_Space.rs"]
pub mod Parse_Skips_Blank_Lines_And_Trims_Surrounding_Space;

#[path = "Parse/Parse_Refuses_Unknown_And_Malformed_Directives.rs"]
pub mod Parse_Refuses_Unknown_And_Malformed_Directives;
