//! # CLI: the parser tree and the dispatch
//!
//! ## Contract
//!
//! - Declares the parser (`Root`, `Verb`, `Run`, `Version`).
//! - `MUST` write out every command and long flag explicitly; the parser is the
//!   single definition of the command surface.
//! - `MUST NOT` re-export a child: a caller names the leaf (`CLI::Run::Fn`)
//!   (mechanism: `pub mod` declarations only).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; `Root` owns the clap parser,
//!   `Verb` owns the verb enum and `Run` owns the dispatcher.
//!
//! Schema index: `CLI` declares the parser tree and its dispatch.

#[path = "Bundle/Root.rs"]
pub mod Root;

#[path = "Bundle/Run.rs"]
pub mod Run;

#[path = "Bundle/Verb.rs"]
pub mod Verb;

#[path = "Bundle/Version.rs"]
pub mod Version;
