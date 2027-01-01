//! # Syntactic::TypeScript::Validate: the tsrs type-check gate for TypeScript
//!
//! ## Contract
//!
//! - `Fn(<Path>, <Fast>, <SkipLibCheck>) -> Result<Report, String>`:
//!   type-checks a script file or a project directory in-process through the
//!   vendored `tsrs` crates.
//! - `Text(<Source>, <Path>, <Fast>, <SkipLibCheck>) -> Result<Report,
//!   String>`: type-checks `Source` as if it were the file at `Path`,
//!   overlaying the text in memory through `wrapvfs` with no disk write; the
//!   overlay also reports the virtual file as existing, so a generated file can
//!   be checked before it is written.
//! - `Gate(<Label>, <Source>, <Path>) -> Result<(), String>`: the one
//!   validation step every TypeScript generator and write path calls; it runs
//!   the shared in-memory overlay with `--noEmit`, `--skipLibCheck` and the
//!   explicit `esnext` target/module, `bundler` resolution and `preserve` JSX
//!   options (a minimal virtual compiler option set, no tsconfig read), filters
//!   the diagnostics to the generated file and refuses any structured error
//!   diagnostic with the label, code, path, line, column and message.
//! - `Counts(<Source>, <Path>) -> Option<BBTreeMap<String, usize>>`: error
//!   codes and their counts, or `None` when the checker cannot run; the
//!   `Eliminate`/`Codegen` validator and `Generator::TypeCheck::Counts`
//!   delegate to this one function.
//! - `MUST` collect diagnostics from the compiler's structured
//!   `diagnostic_sink`, never by parsing printed output (mechanism:
//!   `Capture::ValidateCapture` (`System::diagnostic_sink`)).
//! - Refuses a directory without `tsconfig.json`: `Support::Arguments::Fn`
//!   returns `Err` (mechanism: `Result`).
//! - Refuses a process per run: the compiler runs in-process over `Capture`,
//!   which buffers writes and reports a non-TTY output (mechanism: `System`
//!   impl).
//! - `MUST` be the one tsrs bootstrap and session for the repository:
//!   `Generator::TypeCheck` forwards to these functions instead of opening a
//!   second compiler system (mechanism: the forwarding functions in
//!   `Element/Maintain/Generator/Source/TypeCheck.rs`).
//!
//! ## Limits
//!
//! - Does not write files: every entry point passes `--noEmit`, and `Text`
//!   overlays the source in memory.
//! - Does not spawn a `tsrs` process; `Capture::spawn` delegates only to the
//!   compiler's own `spawn_process` for child programs.
//! - `Text` leaks its wrapped filesystem with `Box::leak` for the process
//!   lifetime.
//! - Does not print the compiler's output; it returns it in
//!   `Report::ValidateReportRow::Output`.
//! - `Gate` uses a virtual path when the caller has no target path; a module
//!   with imports must pass its real target path so resolution reaches the
//!   sibling files.
//! - `Gate` does not synthesize ambient declarations for external types; a
//!   generated file that names an undeclared external type is refused with
//!   `TS2304`/`TS2307` unless the caller supplies the declarations or the
//!   project overlay resolves them.

pub mod Capture;

pub mod Counts;

pub mod Diagnostic;

pub mod Fn;

pub mod Gate;

pub mod Report;

pub mod Support;

pub mod Text;
