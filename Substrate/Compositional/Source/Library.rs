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

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code,
	unused_imports,
	unused_variables,
	unused_assignments,
	unused_mut,
	clippy::single_match,
	clippy::collapsible_match,
	clippy::match_like_matches_macro,
	clippy::needless_match,
	clippy::question_mark,
	clippy::tabs_in_doc_comments,
	clippy::unnecessary_lazy_evaluations
)]

pub use Kernel::Identity::{Digest, Digest_Of};

pub mod Regime;

pub mod Cfg;

pub mod Build;

pub mod Environment;

pub mod Graph;
