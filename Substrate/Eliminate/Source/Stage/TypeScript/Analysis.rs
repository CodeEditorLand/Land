//! # Eliminate::Stage::TypeScript::Analysis: the program walks and collected facts

pub(in crate::Stage::TypeScript) mod CollectHazards;

pub(in crate::Stage::TypeScript) mod Counter;

pub(in crate::Stage::TypeScript) mod EnclosingStatement;

pub(in crate::Stage::TypeScript) mod FreeNames;

pub(in crate::Stage::TypeScript) mod Hazards;

pub(in crate::Stage::TypeScript) mod Scan;

pub(in crate::Stage::TypeScript) mod Statements;
