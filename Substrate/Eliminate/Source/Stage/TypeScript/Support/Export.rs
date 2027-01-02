//! # Eliminate::Stage::TypeScript::Support::Export: inline a module binding exported as default
//!
//! ## Contract
//!
//! - `Default::Fn`: the pass entry. A module-scope `const`/`let`/`var` binding
//!   with one initialiser, one resolved read at the adjacent
//!   `export default <Binding>` statement and no mutation is inlined into that
//!   export; the declaration is removed and the initialiser takes the binding's
//!   place.
//! - `Replace::Fn`: the exported expression: the initialiser text, parenthesised
//!   where an `export default` expression position needs it, or
//!   `(<initialiser> satisfies <Type>)` when the declarator carries a type
//!   annotation.
//! - `Remove::Fn`: the declaration removal range: the declaration line (keeping
//!   the leading comment block and the following blank line when a leading
//!   comment is present), or the one declarator inside a multi-declarator
//!   statement.
//!
//! ## Limits
//!
//! - Only the last declarator of its statement, only when the declaration
//!   statement is immediately followed by its `export default <Binding>`
//!   statement in the module body, so the initialiser is evaluated once at the
//!   same point in module evaluation.
//! - Comments inside the declaration outside the initialiser keep the
//!   declaration unless `Options.Body.InlineComments` is set; a leading comment
//!   block always stays in place.

#[path = "Export/Default.rs"]
pub(in crate::Stage::TypeScript) mod Default;

#[path = "Export/Remove.rs"]
pub(in crate::Stage::TypeScript) mod Remove;

#[path = "Export/Replace.rs"]
pub(in crate::Stage::TypeScript) mod Replace;
