//! # Connective::Test::Round::Assembly: categorized test leaves
//!
//! Schema index: declares the test leaves under `Assembly/`; each leaf owns one
//! test.

#[path = "Assembly/Closure_Follows_Dependency_Edges.rs"]
pub mod Closure_Follows_Dependency_Edges;

#[path = "Assembly/Assembly_Graph_Builds_Materials_And_Providers.rs"]
pub mod Assembly_Graph_Builds_Materials_And_Providers;

#[path = "Assembly/Build_Text_Round_Trips.rs"]
pub mod Build_Text_Round_Trips;
