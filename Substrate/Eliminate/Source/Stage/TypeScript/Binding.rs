//! # Eliminate::Stage::TypeScript::Binding: the initialiser and read predicates

#[path = "Binding/Escapes.rs"]
pub(in crate::Stage::TypeScript) mod Escapes;

#[path = "Binding/Exported.rs"]
pub(in crate::Stage::TypeScript) mod Exported;

#[path = "Binding/Movable.rs"]
pub(in crate::Stage::TypeScript) mod Movable;

#[path = "Binding/NeedsParens.rs"]
pub(in crate::Stage::TypeScript) mod NeedsParens;

#[path = "Binding/Pure.rs"]
pub(in crate::Stage::TypeScript) mod Pure;

#[path = "Binding/Safe.rs"]
pub(in crate::Stage::TypeScript) mod Safe;

#[path = "Binding/Stable.rs"]
pub(in crate::Stage::TypeScript) mod Stable;
