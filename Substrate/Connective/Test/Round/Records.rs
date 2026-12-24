//! # Connective::Test::Round::Records: categorized test leaves
//!
//! Schema index: declares the test leaves under `Records/`; each leaf owns one
//! test.

#[path = "Records/Port_Text_Round_Trips.rs"]
pub mod Port_Text_Round_Trips;

#[path = "Records/Attribute_Text_Round_Trips.rs"]
pub mod Attribute_Text_Round_Trips;

#[path = "Records/Activation_Receipt_Round_Trips.rs"]
pub mod Activation_Receipt_Round_Trips;
