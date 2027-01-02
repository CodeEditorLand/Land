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
//! - `Const::Fn` MUST build one `const` declaration as a typed OXC AST node
//!   (`Declaration`) so generators never hand-print a declaration wrapper.
//! - `JSON::Fn` MUST serialize through `serde_json`; `HTML_JSON::Fn` MUST
//!   escape `<`, `>`, `&`, U+2028 and U+2029 after JSON serialization so the
//!   result can sit in a `<script>` or HTML data block.
//! - `CSS_String::Fn` MUST render a CSS string literal through `lightningcss`,
//!   never a hand-written CSS escaper.
//! - `HTML_Text::Fn`/`HTML_Attribute::Fn` MUST escape the HTML metacharacters
//!   `&`, `<`, `>`, `"` and `'` for text and quoted attribute values through
//!   `Hosted::Escape::HTML::With_Apostrophe::Fn`.
//! - `Template::Fn` MUST escape a value for a template-literal quasi (`\`,
//!   newline, CR, tab, U+2028, U+2029, `$` and backtick) so it cannot open an
//!   expression or close the literal.
//! - `Regex::Fn` MUST backslash-escape every regular-expression metacharacter
//!   (`\ ^ $ . | ? * + ( ) [ ] { } /`) so a value matches literally inside a
//!   JavaScript regex literal.
//! - `Module::Fn(Sections)` MUST compose one generator module from typed
//!   `Model::Module::Section` rows through `Model::Module::New` and print it
//!   through `Machine::Entry::Render_Module::Fn`; `Section::*` MUST construct
//!   sections from the canonical `Model::Declare` rows (`Import_Decl`,
//!   `Type_Decl`, `Type_Member`, `Patch`) so generators never hand-print a
//!   declaration wrapper; raw text sections are only authored headers, comments
//!   and separators.
//!
//! ## Limits
//!
//! - `HTML_*` covers text, quoted attribute and quoted JSON contexts only; URL,
//!   event-handler and raw script/style contexts remain caller policy.
//! - `CSS_String` is a CSS string literal, not a whole stylesheet or a
//!   `<style>` embedding. Use `lightningcss` stylesheet parsing/printing for
//!   full sheets.
//! - `Program` normalises whitespace and comment placement; use
//!   `TypeScript::Rewrite` span edits when authored bytes outside the changed
//!   node must survive.
//! - `Expression` prints an expression, not a statement; use `Program`, the
//!   `Module`/`Section` composer or `Machine` for declarations and modules.
//! - `Module` renders without the tsrs gate; the shared write stage type-checks
//!   each changed `.ts` at its real path. `Module` owns no second printer.

pub mod CSS_String;

pub mod Const;

pub mod Expression;

pub mod Fault;

pub mod HTML_Attribute;

pub mod HTML_JSON;

pub mod HTML_Text;

pub mod JSON;

pub mod Module;

pub mod Node;

pub mod Program;

pub mod Regex;

pub mod Section;

pub mod String;

pub mod Template;

pub mod Type;

pub mod Declaration;
