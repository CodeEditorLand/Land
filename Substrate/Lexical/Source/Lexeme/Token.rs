//! # Lexical::Lexeme::Token: PascalCase tokenising and plural-tolerant comparison
//!
//! ## Contract
//!
//! - `Tokens::Fn` MUST split a PascalCase name into lowercase alphanumeric
//!   tokens; `Capitalise::Fn` MUST uppercase the first character and `Pascal`
//!   MUST capitalise each `-`/`_` part.
//! - `Same::Fn` MUST accept equal tokens and plural pairs (`s` / `es`).
//! - `Key::Fn` MUST lowercase, drop a leading `provide`/`prepare`, and keep
//!   only alphanumerics.
//!
//! ## Limits
//!
//! - Pure string helpers; no matching policy or scoring.

pub mod Capitalise;

pub mod Key;

pub mod Pascal;

pub mod Same;

pub mod Tokens;
