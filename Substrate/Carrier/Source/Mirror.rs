//! # Carrier::Mirror: typed TypeScript mirror model for the Common Interface projections
//!
//! ## Contract
//!
//! - `Model` owns the shared mirror row types (`Module`, `Declaration`,
//!   `Type`, `Member`, `Import`, `Material`); `Container` and `Ontology` author
//!   the per-module rows for `Element/Common/TypeScript/Interface/Container*.ts`
//!   and `Interface/Ontology*.ts`; `Modules::All` lists every generated module
//!   in deterministic order.
//! - Closed family labels, classification maps, capability role/flag tables,
//!   relation inverse/predicate sets, facet field names, lifecycle scores and
//!   placeholder state scores are read from the owning Carrier enum
//!   `ALL`/`As_Str` and owner functions at generation time; the mirror authors
//!   only TypeScript-facing interface/alias/const shapes.
//! - `Carrier::Mirror` never depends on `Syntactic` or Maintain; the generator
//!   converts these rows to `Syntactic::TypeScript::Emit` sections.
//!
//! ## Limits
//!
//! - Data rows only; no emission, parsing, file I/O or validation.
//! - `Ontology/SelfSolution.ts` is not mirrored: its Carrier owner (root
//!   493d94d9) and Common output (Element/Common b30e447c) were scrapped, so
//!   no SelfSolution mirror rows or module exist.

pub mod Container;

pub mod Model;

pub mod Modules;

pub mod Ontology;
