//! # Style::Blank::TypeScript: the blank-line rule for TypeScript source
//!
//! ## Contract
//!
//! - `Transform::Fn(Source:&str) -> String`: the source with a blank line after
//!   every boundary that earns one.
//! - `MUST` read code delimiters, string/template/comment spans and statement
//!   boundaries from OXC (`oxc_parser` tokens and program, `oxc_ast` statement
//!   and comment nodes, `oxc_span` spans), never from a hand character scanner
//!   (mechanism: `Parse`, `Read`, `Info`).
//! - `MUST` fence `import`/`export { ... }` declaration blocks and comment-only
//!   lines so neither earns a blank line (mechanism: the AST `Statement` spans
//!   and `Program.comments` collected in `Read`).
//! - `MUST` keep the line rule itself in `Style::Blank` (`State::BlankStateRow`,
//!   `Scan::BlankScan`, `Step::Fn`, `Insert::Fn`); this module only reports what
//!   one line did.
//!
//! ## Limits
//!
//! - Does not remove an existing blank line.
//! - Applies to `.ts`, `.tsx`, `.js` and `.jsx`; callers own the extension
//!   decision. The text is parsed as TypeScript, then as TSX when TypeScript
//!   reports a diagnostic; formatting never refuses a file.
//! - A text for which OXC produces no token stream (a fatal parse) is returned
//!   unchanged rather than scanned by hand.
//! - Template interpolation braces are part of the OXC template token, not
//!   separate `{`/`}` tokens, so a template expression does not move the brace
//!   depth.
//!
//! Implementation detail: `Info` is the per-line projection of the OXC parse
//! used only by `Transform`; `Read` fills it.

mod Info;

mod Line_Of;

mod OpenBraceMaxDepth;

mod Read;

mod Starts;

pub mod Transform;

#[cfg(test)]
mod Tests;
