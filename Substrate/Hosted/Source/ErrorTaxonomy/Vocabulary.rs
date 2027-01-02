//! # Hosted::ErrorTaxonomy::Vocabulary: the closed error-category, severity and payload-shape vocabularies
//!
//! ## Contract
//!
//! - `Category::Enum`: coarse error family used for routing, presentation and
//!   metrics.
//! - `Severity::Enum`: severity word shared with the diagnostic primitive
//!   (`Diagnostic::Severity`).
//! - `Shape::Enum`: payload shape of the matching `Error_Common::Enum` variant.
//!
//! ## Limits
//!
//! - Pure vocabulary; no I/O, no state.

pub mod Category;

pub mod Severity;

pub mod Shape;
