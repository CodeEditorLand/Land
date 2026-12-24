//! # Eliminate::Contract: the rules, failures and aliases every pass shares
//!
//! ## Contract
//!
//! - `Error::Enum`: the closed set of failures (`Parse`, `Script`, `Write`).
//! - `Result::Type<T>`: the result alias fixed to `Error::Enum`.
//! - `Language::Enum` and `Language::Of::Fn`: the one extension table the crate
//!   and its callers read.
//! - `Options::Struct`: the two rules of one inlining pass (`MaxSize`,
//!   `InlineComments`); `Options::Struct::Default()` starts from
//!   `Fallback::Size::Const`.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its contract and
//!   refusals.
//! - The walk flags live in `Maintain`'s `CLI::Eliminate::Struct`; the fallback
//!   values live in the crate-root `Fallback` category.

pub mod Error;

pub mod Language;

pub mod Options;

pub mod Result;
