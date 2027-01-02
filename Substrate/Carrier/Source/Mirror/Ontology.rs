//! # Carrier::Mirror::Ontology: Canonical Type Ontology interface mirror modules
//!
//! ## Contract
//!
//! - Child leaves mirror `Element/Common/TypeScript/Interface/Ontology.ts` and
//!   its `Ontology/*.ts` modules from the Carrier Ontology owner rows.
//!
//! ## Limits
//!
//! - Module declarations only; each leaf owns its `Module()` row; the scrapped
//!   SelfSolution output has no mirror module (owner 493d94d9 / Common b30e447c).

pub mod Barrel;

pub mod Capabilities;

pub mod Classification;

pub mod Descriptor;

pub mod Identity;

pub mod Instances;

pub mod Registry;

pub mod Relations;

pub mod UniversalType;

pub mod Validation;
