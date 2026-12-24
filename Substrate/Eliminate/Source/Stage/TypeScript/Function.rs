//! # Eliminate::Stage::TypeScript::Function: inline a single-use function declaration

#[path = "Function/ExportedDeclaration.rs"]
pub(in crate::Stage::TypeScript) mod ExportedDeclaration;

#[path = "Function/Forbidden.rs"]
pub(in crate::Stage::TypeScript) mod Forbidden;

#[path = "Function/FreeBody.rs"]
pub(in crate::Stage::TypeScript) mod FreeBody;

#[path = "Function/Inline.rs"]
pub(in crate::Stage::TypeScript) mod Inline;
