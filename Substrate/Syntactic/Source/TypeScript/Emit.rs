//! # Syntactic::TypeScript::Emit: safe structured emission
//!
//! ## Contract
//!
//! - `String::Fn`/`String::Quote::Fn` MUST render JavaScript string literals
//!   through OXC's `Codegen::print_string`, never a hand-written escaper.
//! - `Expression::Fn` MUST parse one complete expression through OXC and print
//!   it through OXC; invalid expressions are refused with structured
//!   diagnostics.
//! - `Program::Fn` MUST print a parsed or generated OXC `Program` through
//!   `oxc_codegen`; it is the whole-program formatter, not a minimal patch.
//! - `Node::Fn` MUST print one OXC AST node through `oxc_codegen`'s `Gen` with
//!   the caller's `Context`, so typed node emitters do not open-code the
//!   `Codegen::new()`/`print`/`into_source_text` sequence.
//! - `Json::Fn` MUST serialize through `serde_json`; `Html_Json::Fn` MUST
//!   escape `<`, `>`, `&`, U+2028 and U+2029 after JSON serialization so the
//!   result can sit in a `<script>` or HTML data block.
//! - `Css_String::Fn` MUST render a CSS string literal through `lightningcss`,
//!   never a hand-written CSS escaper.
//! - `Html_Text::Fn`/`Html_Attribute::Fn` MUST escape the HTML metacharacters
//!   `&`, `<`, `>`, `"` and `'` for text and quoted attribute values through
//!   `Hosted::Escape::HTML::With_Apostrophe::Fn`.
//! - `Template::Fn` MUST escape a value for a template-literal quasi (`\`,
//!   newline, CR, tab, U+2028, U+2029, `$` and backtick) so it cannot open an
//!   expression or close the literal.
//! - `Regex::Fn` MUST backslash-escape every regular-expression metacharacter
//!   (`\ ^ $ . | ? * + ( ) [ ] { } /`) so a value matches literally inside a
//!   JavaScript regex literal.
//!
//! ## Limits
//!
//! - `Html_*` covers text, quoted attribute and quoted JSON contexts only; URL,
//!   event-handler and raw script/style contexts remain caller policy.
//! - `Css_String` is a CSS string literal, not a whole stylesheet or a
//!   `<style>` embedding. Use `lightningcss` stylesheet parsing/printing for
//!   full sheets.
//! - `Program` normalises whitespace and comment placement; use
//!   `TypeScript::Rewrite` span edits when authored bytes outside the changed
//!   node must survive.
//! - `Expression` prints an expression, not a statement; use `Program` or
//!   `Machine` for declarations and modules.

pub mod Css_String;

pub mod Expression;

pub mod Fault;

pub mod Html_Attribute;

pub mod Html_Json;

pub mod Html_Text;

pub mod Json;

pub mod Node;

pub mod Program;

pub mod Regex;

pub mod String;

pub mod Template;
