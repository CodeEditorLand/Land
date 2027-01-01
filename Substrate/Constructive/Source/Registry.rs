//! # Registry: the settled table machinery shared by every build script
//!
//! ## Contract
//!
//! - `Output::Write::Fn`, `Macro::Emit_Registry`, `Macro::Render_Registry`,
//!   `Macro::Table`, `Contract::Registry_Render::ContractRegistry_Render`,
//!   `Contract::Registry_Spec::ContractRegistry_Spec` and
//!   `Output::Write_Target::Fn` MUST turn store rows into
//!   `Generated/<Family>.rs` templates; `Registry::Fixpoint::Settle::Fn` is the
//!   settlement recursor in `Registry/Fixpoint/Settle.rs`; `Constructive::Emit`
//!   MUST re-export `Settle_Registries`.
//! - A registry set not settling in eight passes MUST be refused by name; a
//!   missing `OUT_DIR` MUST be refused where the expanded form is written.
//!
//! ## Limits
//!
//! - One mechanism shared by build scripts; the settlement loop lives in
//!   `Registry/Fixpoint/Settle.rs`, no copied loop.
//! - No family-specific logic in the loop.

#[macro_use]
pub mod Macro;

pub mod Contract;

pub mod Output;

pub mod Fixpoint;
