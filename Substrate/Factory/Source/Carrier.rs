//! # Factory::Carrier: canonical Container rows for authored declarations
//!
//! ## Contract
//!
//! - `DeclarationKind` is the canonical Container subject owned by
//!   `Declaration` (its `Body`/`Struct` is the Kind::Body); `DeclarationRow =
//!   Carrier::Container<DeclarationKind>` re-exports the canonical row alias
//!   without a parallel body copy.
//!
//! ## Limits
//!
//! - Alias only; lexing, expansion and reporting stay in the existing modules.

/// Canonical authored declaration Kind alias.
pub type DeclarationKind = crate::Declaration::DeclarationKind;

/// Canonical authored declaration Container row alias.
pub type DeclarationRow = crate::Declaration::FactoryDeclaration;
