//! # Style::Blank: the blank line a statement boundary earns
//!
//! ## Contract
//!
//! - `State::BlankStateRow`: the depth one line leaves behind: `Block`,
//!   `Paren`, `Brace`, `Import`, `InImport` and the `Stack` of brace depths at
//!   each open parenthesis.
//! - `Scan::BlankScan`: what one line did: `Paren` and `Brace` deltas, the last
//!   code character `Last`, and whether it ends inside a `Block` comment or a
//!   `String`.
//! - `Step::Fn(State:&mut State::BlankStateRow, Scan:&Scan::BlankScan)`: apply
//!   one line's deltas to the depth state, recording the brace depth at each
//!   open parenthesis before the line's own brace delta.
//! - `Insert::Fn(State:&State::BlankStateRow, Last:Option<char>, Next:&str,
//!   OpenBraceMaxDepth:usize) -> bool`: whether a blank line follows a line
//!   that ended with `Last` before `Next`.
//! - `Closing::Fn(Line:&str) -> bool` and `Chain::Fn(Line:&str) -> bool`:
//!   whether the line continues the previous thought (a leading `}`, `)`, `]`,
//!   `,`, `;` or `.`).
//! - `MUST` return `false` from `Insert::Fn` when `Last` is `None`, `Next` is
//!   blank, or `Next` starts with a closing delimiter or a chain (mechanism:
//!   early return, `Closing`, `Chain`).
//! - `MUST` return `true` from `Insert::Fn` after `;`, `}` or `)` only at paren
//!   depth zero or when the brace depth exceeds the enclosing call's opening
//!   brace depth, after `,` only at paren depth zero or at the enclosing call's
//!   own brace depth, and after `{` only at paren depth zero and brace depth at
//!   most `OpenBraceMaxDepth` (mechanism: `match`).
//!
//! ## Limits
//!
//! - Decides boundaries only; the language scanner in `TypeScript` decides
//!   which delimiters are code.
//! - Does not remove an existing blank line.
//!
//! Cohesive mechanism: `State`, `Scan`, `Step`, `Insert`, `Closing` and
//! `Chain` share the depth state the dialect scanner feeds; splitting them
//! would separate the rule from the state it reads.
//!
//! Because: Prettier decides a line's shape, not its breathing room, so the
//! boundary is inserted before the program folds it into its own layout.

pub mod Chain;

pub mod Closing;

pub mod Insert;

pub mod Scan;

pub mod State;

pub mod Step;

pub mod TypeScript;
