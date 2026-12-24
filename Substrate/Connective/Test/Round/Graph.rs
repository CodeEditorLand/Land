//! # Connective::Test::Round::Graph: categorized test leaves
//!
//! Schema index: declares the test leaves under `Graph/`; each leaf owns one
//! test.

#[path = "Graph/Graph_Text_Round_Trips.rs"]
pub mod Graph_Text_Round_Trips;

#[path = "Graph/Fold_Refuses_A_Dangling_Connection.rs"]
pub mod Fold_Refuses_A_Dangling_Connection;

#[path = "Graph/Fold_Deduplicates_Nodes_And_Connections.rs"]
pub mod Fold_Deduplicates_Nodes_And_Connections;

#[path = "Graph/Fold_Refuses_A_Cycle.rs"]
pub mod Fold_Refuses_A_Cycle;

#[path = "Graph/Subgraph_Empty_Keep_Is_Empty.rs"]
pub mod Subgraph_Empty_Keep_Is_Empty;

#[path = "Graph/Validate_Refuses_Dangling_Connection.rs"]
pub mod Validate_Refuses_Dangling_Connection;

#[path = "Graph/Node_And_Connection_Round_Trip.rs"]
pub mod Node_And_Connection_Round_Trip;

#[path = "Graph/Vocabulary_Enums_Round_Trip.rs"]
pub mod Vocabulary_Enums_Round_Trip;
