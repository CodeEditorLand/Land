//! # Factory::Expand: authored token stream to expanded token stream
//!
//! ## Contract
//!
//! - One authored Rust source string MUST lex with `proc_macro2`, replace every
//!   lexeme macro call with its expansion, resolve `Bind("key")` through a
//!   `Provider`, and render.
//! - Source that cannot be lexed, an unknown shape/atom, wrong arity or
//!   malformed pipe MUST be refused with path/message.
//!
//! ## Limits
//!
//! - Proc-macro face and build-time emitter share one expander; no syntax tree.
//! - Lexeme call and expansion are token sequences.
//! - A `Bind` without a provider value: refused by key.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Bind;

mod CallAt;

pub mod Entry;

mod HasLexeme;

mod ImportAt;

mod LAt;

mod Prunable;

mod Rewrite;

pub mod WithProvider;
