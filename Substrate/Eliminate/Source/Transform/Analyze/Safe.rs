//! # Eliminate::Transform::Analyze::Safe: is this initialiser small and sound
//!
//! ## Contract
//!
//! - `Fn::Fn(E:&Expr, MaxSize:usize) -> bool`: whether the expression's
//!   expression-node count is at most `MaxSize` and it contains no `unsafe`
//!   block.
//! - `Pure::Fn(E:&Expr) -> bool`: whether the expression is a literal, a path,
//!   a field of one, a parenthesised one or a reference to one; any call,
//!   index, temporary, branch or block is impure.
//! - `Movable::Fn(E:&Expr) -> bool`: whether the expression may move past an
//!   intervening statement - a literal, a bare path, a parenthesised one or a
//!   reference to one; a field read is not movable because it copies the field
//!   and leaves the base movable.
//! - `Crossable::Fn(E:&Expr) -> bool`: whether the expression is a pure read, a
//!   chain of allowlisted pure method calls on one, or a literal
//!   array/tuple/struct of them; `Quiet::Fn(E, Stmts) -> bool`: whether the
//!   statements neither write, shadow nor call a non-borrow method on a free
//!   name of the expression (mechanism: `Check::QuietCheck::CheckQuietCheck`,
//!   `Check::FreeNames::CheckFreeNames`, `Check::Mentions::Fn`).
//! - `Unused::Fn(E:&Expr, Stmts:&[Stmt]) -> bool`: whether the initialiser's
//!   free names are never mentioned in `Stmts`.
//! - `MUST` count every expression node the visitor reaches (mechanism:
//!   `Measure::NodeCounter::MeasureNodeCounter`).
//! - `MUST` treat an `unsafe` block anywhere in the tree as unsafe (mechanism:
//!   `Measure::UnsafeDetector::MeasureUnsafeDetector`).
//!
//! ## Limits
//!
//! - Does not check whether a free variable is still live; that is
//!   `Live::Fn::Fn`.
//! - Does not check the position the expression lands in; that is
//!   `Decide::Paren` and the caller's borrow flag.
//! - Counts expression nodes only; statements, patterns and types are not
//!   counted.
//!
//! Implementation detail: `Measure::NodeCounter::MeasureNodeCounter`,
//! `Measure::NodeCount::Fn`, `Measure::UnsafeDetector::MeasureUnsafeDetector`,
//! `Measure::ContainsUnsafe::Fn` and
//! `Measure::EffectDetector::MeasureEffectDetector` are the walks this module
//! alone performs.

mod Support;

pub mod Crossable;

pub mod Fn;

pub mod Movable;

pub mod Pure;

pub mod Quiet;

pub mod Unused;

#[cfg(test)]
mod Tests;
