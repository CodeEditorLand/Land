//! # Compositional: the typed regime and composition vocabulary
//!
//! ## Contract
//!
//! - `Regime`, `Cfg`, `Build`, `Environment` and `Graph` MUST own the declared
//!   regime axes/token modules, pure cfg-name set, build-script shim data,
//!   `.env.Land*` reader and the connective graph
//!   (`Node`/`Edge`/`Connection`/`Connective`/`Port`).
//! - No store, Element or Connective dependency; only std, quote, Kernel,
//!   Composite, Evidential, syn, prettyplease, proc-macro2 and toml.
//!
//! ## Limits
//!
//! - Typed vocabulary only; build composition stays in its consumers.
//! - No free-string regimes.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

pub use Kernel::Identity::{Digest, Digest_Of};

pub mod Regime;

pub mod Cfg;

pub mod Build;

pub mod Environment;

pub mod Graph;
