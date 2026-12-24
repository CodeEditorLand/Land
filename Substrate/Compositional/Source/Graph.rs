//! # Compositional::Graph: the FPGA-like connective graph
//!
//! ## Contract
//!
//! - `Node` MUST cover material, provider, operation, assembly, cell, rail,
//!   report, evidence, machine, cue, guard, activation, invocation, receipt,
//!   parameter, binding, check, capability, composition, route and manifest.
//! - `Connection` MUST be a typed edge between two nodes; `Connective` MUST
//!   fold to one canonical graph with one stable digest.
//! - `Fold` MUST deduplicate nodes/connections and MUST report a cycle instead
//!   of emitting a non-terminating closure.
//! - `Cell` MUST own its state and borrow its ports; the graph is
//!   compiled/folded at build time, not interpreted at run time.
//!
//! ## Limits
//!
//! - Data and pure fold only; no runtime registry or interpreter.
//! - Digests MUST sort nodes/connections by canonical key before hashing; no
//!   timestamps or iteration-order input.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

use bbtree::unsync::{BBTreeMap, BBTreeSet};


pub mod Vocabulary;

pub mod Structure;

pub mod Fold;

pub mod Macro;
