//! # Syntactic::TypeScript::SourceType: the extension-to-SourceType mapping
//!
//! ## Contract
//!
//! - `Fn::Fn(<Path>)` and `From_Extension::Fn(<Extension>)` MUST be the one
//!   extension-to-`oxc_span::SourceType` mapping every Element calls; an
//!   unknown extension MUST return `None`.
//!
//! ## Limits
//!
//! - Mapping only; no parser call.

pub mod Fn;

pub mod From_Extension;
