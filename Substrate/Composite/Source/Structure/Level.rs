//! # Composite::Level: the five Composite levels, outer to inner
//!
//! ## Contract
//!
//! - `Level` enumerates Products -> Application -> Orchestration -> Assemblies
//!   -> Composite; `Depth` is the distance from the pure layer; `All` returns
//!   every level outer to inner; `Parse` reads one by name.
//!
//! ## Limits
//!
//! - Pure value type; no ordering beyond the enum's derived `Ord`.

pub mod Level;
