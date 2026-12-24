//! # Connective::Test::Cfg::Capability: categorized test leaves
//!
//! Schema index: declares the test leaves under `Capability/`; each leaf owns
//! one test.

#[path = "Capability/Capability_Name_Uses_The_Prefix.rs"]
pub mod Capability_Name_Uses_The_Prefix;

#[path = "Capability/Capability_Flag_Derives_From_The_Capability_Name.rs"]
pub mod Capability_Flag_Derives_From_The_Capability_Name;
