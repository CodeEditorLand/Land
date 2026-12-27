//! # Hosted::Test::Behavior::Stdio: best-effort standard stream regressions
//!
//! ## Contract
//!
//! - `Writes_Report_Success_On_Open_Streams`: `Stdio::{Stdout, Stderr, Flush,
//!   Warn}` return `true` on open streams and the macros expand and run.
//! - `Closed_Pipe_Writes_Do_Not_Panic`: the same functions and macros return
//!   normally when both inherited streams are closed pipes.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Stdio/Writes_Report_Success_On_Open_Streams.rs"]
pub mod Writes_Report_Success_On_Open_Streams;

#[path = "Stdio/Closed_Pipe_Writes_Do_Not_Panic.rs"]
pub mod Closed_Pipe_Writes_Do_Not_Panic;
