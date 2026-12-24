//! # Hosted::Rust: structured Rust emitter nodes
//!
//! ## Contract
//!
//! - Declares the leaves: `Indent`, `Quote`, `Field`, `Struct`, `Value`,
//!   `ConstTable`, `Block`, `Fn`, `Doc` and `Blank` (`Fn`).
//! - `MUST` indent by tabs only and leave empty lines empty (mechanism:
//!   `Indent::Fn`).
//! - `MUST` keep generated shape and indentation identical across Elements
//!   (mechanism: every emitter composes these nodes).
//!
//! ## Limits
//!
//! - Pure string builders: no parsing or validation of the Rust they receive.
//! - Callers MUST compose nodes and never embed whole Rust blocks in string
//!   literals.
//!
//! Because: every Element that emits generated Rust (a row struct, a const
//! table, a small accessor) composes the same nodes, so the generated shape
//! and indentation stay identical across Elements.
//!
//! ## Categories
//!
//! - `Nodes` groups `Indent`, `Block`, `ConstTable`, `Struct`, `Field`, `Value`
//!   and `Quote`.
//! - `Text` groups `Blank`, `Doc` and `Fn`.
//!
//! Both categories are public and re-exported at this root, so every original
//! path (`Rust::<Child>`) remains valid.
//!
//! Schema index: `Rust` declares its category routers.

pub mod Nodes;

pub mod Text;

pub use Nodes::*;

pub use Text::*;
