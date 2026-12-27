//! # Hosted::Stdio: best-effort standard stream output
//!
//! ## Contract
//!
//! - `Stderr::Fn(<Arguments>) -> bool` MUST write `<Arguments>` to standard
//!   error and return `false` when the stream is closed or the write fails; it
//!   MUST NOT panic.
//! - `Stdout::Fn(<Arguments>) -> bool` MUST do the same for standard output.
//! - `Flush::Fn() -> bool` MUST flush standard output and return `false` when
//!   the flush fails; it MUST NOT panic.
//! - `Warn::Fn(<Arguments>) -> bool` MUST write `<Arguments>` followed by one
//!   newline to standard error and return `false` when the write fails; it MUST
//!   NOT panic.
//! - `BestEffort_Stderr!(...)` and `BestEffort_Stdout!(...)` MUST expand to the
//!   matching best-effort write with `format_args!` and ignore its result.
//!
//! ## Limits
//!
//! - `Stderr`/`Stdout` append nothing; the caller owns the exact text and line
//!   ending. `Warn` appends exactly one newline.
//! - Not a logger: tags, filtering, deduplication and warning prefixes stay
//!   with Console::DevLog and each caller.
//!
//! Because: a closed inherited stdout/stderr pipe must never abort a host
//! process through `eprintln!`/`println!` or an unwrapped write.

pub mod BestEffort_Stderr;

pub mod BestEffort_Stdout;

pub mod Flush;

pub mod Stderr;

pub mod Stdout;

pub mod Warn;
