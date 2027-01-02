//! # Eliminate::Stage::TypeScript::Support::Return: reduce single-return bodies
//!
//! ## Contract
//!
//! - `Block::Fn`: the single `return <expression>;` body check shared by the
//!   arrow and function candidates.
//! - `Arrow::Fn`: an arrow block body holding only `return <expression>;` becomes
//!   a concise body, parenthesising an object or sequence expression.
//! - `Function::Fn`: a function expression (or anonymous default-export
//!   declaration) with that body becomes the matching arrow.
//! - `Reduce::Fn`: the pass entry; applies the first eligible reduction and
//!   refuses a rewrite that no longer parses.
//!
//! ## Limits
//!
//! - A body with comments outside the return expression or with directives is
//!   kept; comments inside the expression survive the byte slice.

#[path = "Return/Arrow.rs"]
pub(in crate::Stage::TypeScript) mod Arrow;

#[path = "Return/Block.rs"]
pub(in crate::Stage::TypeScript) mod Block;

#[path = "Return/Function.rs"]
pub(in crate::Stage::TypeScript) mod Function;

#[path = "Return/Reduce.rs"]
pub(in crate::Stage::TypeScript) mod Reduce;
