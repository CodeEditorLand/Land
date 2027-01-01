//! # Style::Blank::TypeScript::OpenBraceMaxDepth: the `{` blank-line depth
//!
//! ## Contract
//!
//! - `Const` MUST be the brace depth at which a `{` still earns a blank line.
//!
//! ## Limits
//!
//! - One covers `class`, `function`, `interface`, `enum` and `namespace`.

/// The brace depth at which a `{` still earns a blank line.
///
/// One covers `class`, `function`, `interface`, `enum` and `namespace`;
/// the `if`, `for` and arrow bodies inside one are left alone.
pub(super) const Const: usize = 1;
