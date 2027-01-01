//! # Eliminate::Transform::Analyze::Live: does every free variable survive
//!
//! ## Contract
//!
//! - `Fn::Fn(Initializer:&Expr, StmtsBetween:&[Stmt]) -> bool`: whether every
//!   free identifier the initialiser reads survives `StmtsBetween` to the use
//!   site.
//! - `AtUse::Fn(Initializer:&Expr, Use:&Stmt) -> bool`: whether the use
//!   statement moves none of the initialiser's free variables before it reads
//!   them.
//! - `Captures::Fn(Literal:&str, Target:&str) -> bool`: whether a string
//!   literal token's text carries a `{Target}` capture.
//! - `CollidesBefore::Fn(Initializer:&Expr, Use:&Stmt, Read:Span) -> bool`:
//!   whether a free identifier of the initialiser also appears in an expression
//!   evaluated before `Read`, so the spliced text would read or move the value
//!   next to an earlier use of it.
//! - `MUST` return `true` when the initialiser has no free identifier or there
//!   are no statements between (mechanism: `match`).
//! - `MUST` treat a by-value use in a call argument, struct field, array,
//!   tuple, return value or `let` right-hand side as a move (mechanism:
//!   `Move::MoveDetector::MoveMoveDetector`).
//!
//! ## Limits
//!
//! - Tracks bare paths and macro token names only; a qualified path (`a::b`) is
//!   not tracked.
//! - Treats a bare reference (`&x`) and a `BorrowMethod` receiver as borrows,
//!   not moves; a call argument inside either is still a move. Skips arithmetic
//!   operands in `AtUse::Fn` and `CollidesBefore::Fn`.
//! - Is conservative: keeping a safe binding is preferred to inlining one whose
//!   free variable has been moved.
//!
//! Implementation detail:
//! `Collect::FreeIdentifierCollector::CollectFreeIdentifierCollector`,
//! `Collect::CollectFreeIdentifiers::Fn`, `Collect::CollectTokenNames::Fn`,
//! `Collect::CollectFormatNames::Fn`, `Collect::PushName::Fn`,
//! `Move::IsMovedInStmts::Fn` and `Move::MoveDetector::MoveMoveDetector` are
//! the walks this module alone performs.

pub mod AtUse;

mod Before;

pub mod Captures;

mod Collect;

pub mod CollidesBefore;

pub mod Fn;

mod Move;
