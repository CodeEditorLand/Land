//! # Eliminate::Stage::TypeScript::Analysis: the program walks and collected facts

#[path = "Analysis/CollectHazards.rs"]
pub(in crate::Stage::TypeScript) mod CollectHazards;

#[path = "Analysis/Counter.rs"]
pub(in crate::Stage::TypeScript) mod Counter;

#[path = "Analysis/EnclosingStatement.rs"]
pub(in crate::Stage::TypeScript) mod EnclosingStatement;

#[path = "Analysis/FreeNames.rs"]
pub(in crate::Stage::TypeScript) mod FreeNames;

#[path = "Analysis/Hazards.rs"]
pub(in crate::Stage::TypeScript) mod Hazards;

#[path = "Analysis/Scan.rs"]
pub(in crate::Stage::TypeScript) mod Scan;

#[path = "Analysis/Statements.rs"]
pub(in crate::Stage::TypeScript) mod Statements;
