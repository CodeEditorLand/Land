//! # Eliminate::Stage::TypeScript::Edit: the byte edits and leading comments

#[path = "Edit/Apply.rs"]
pub(in crate::Stage::TypeScript) mod Apply;

#[path = "Edit/DeclaratorRange.rs"]
pub(in crate::Stage::TypeScript) mod DeclaratorRange;

#[path = "Edit/Leading.rs"]
pub(in crate::Stage::TypeScript) mod Leading;

#[path = "Edit/LineRange.rs"]
pub(in crate::Stage::TypeScript) mod LineRange;
