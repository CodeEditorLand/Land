//! # Spatial::Test::Cell::Address: categorized test leaves
//!
//! Schema index: declares the test leaves under `Address/`; each leaf owns one
//! test.

#[path = "Address/Key_And_Parse_Key_Round_Trip_And_Refuse_Bad_Text.rs"]
pub mod Key_And_Parse_Key_Round_Trip_And_Refuse_Bad_Text;

#[path = "Address/Level_Face_Parent_And_Child_Match_The_S2_Layout.rs"]
pub mod Level_Face_Parent_And_Child_Match_The_S2_Layout;

#[path = "Address/Hash_And_Cell_Of_Hash_Are_Deterministic.rs"]
pub mod Hash_And_Cell_Of_Hash_Are_Deterministic;

#[path = "Address/Zero_Cell_Arithmetic_Is_Total.rs"]
pub mod Zero_Cell_Arithmetic_Is_Total;

#[path = "Address/Parse_Key_Refuses_Non_Canonical_Uppercase_Hex.rs"]
pub mod Parse_Key_Refuses_Non_Canonical_Uppercase_Hex;
