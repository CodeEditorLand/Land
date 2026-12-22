//! # Hosted::SourceFamily: corroboration source family classification
//!
//! ## Contract
//!
//! - Declares the leaves: `Family` (label classification and the family names),
//!   `Lineage` (the independence lineage), `IndependentFamilies` (the distinct
//!   known lineages) and `Independent` (two or more lineages).
//! - `MUST` collapse only `Replay` into `Probe` (mechanism: `Lineage::Fn`).
//! - `MUST` require at least two distinct known lineages for independence
//!   (mechanism: `Independent::Fn`).
//!
//! ## Limits
//!
//! - Pure string classification; no file reads.
//! - Unknown labels never contribute to independence.
//!
//! Schema index: `SourceFamily` declares its child modules.

pub mod Family;

pub mod Independent;

pub mod IndependentFamilies;

pub mod Lineage;
