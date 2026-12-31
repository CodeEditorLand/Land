//! # Kernel: the common library below every substrate
//!
//! ## Contract
//!
//! - `Identity`: digests (`Digest_Of`, `Digest`, `Digest_Rows`, `Verify`),
//!   lowercase hex (`Hex`), canonical text (`Canonical`) and the validation
//!   checks (`Require`, `One_Of`, `Sealed`).
//! - `Fix`: the bounded fixed-point driver (`Fix`, `Fix_Error`).
//! - `Group`: a counted group of values (`Group`); plural names are not a type
//!   - a group is `Group<T>`.
//! - `Carried`: an identity carried with its item (`Carried<Identity, Item>`).
//! - `Lens`: a typed getter/setter pair over a part of a whole (`Lens<Whole,
//!   Part>`).
//! - `Refusal`: a typed refusal (`Refusal`) with a stable `Kind` and detail.
//! - `Position`: a zero-based position in a sequence (`Position`).
//! - `Shape`: the arity shape of a value (`Empty`, `One`, `Many(Count)`).
//! - `Optional`: zero or one owned value (`Empty`, `Full(Value)`); the
//!   value-level absence primitive (L7), not the universal
//!   `Carrier::Container<Subject: Kind>` row.
//! - `Algebra` / `Coalgebra`: pure fold (`Fold`) and unfold (`Unfold`) traits.
//! - `Recursor`: one recursor's action on a fact (`Apply(<Fact>) -> <Out>`).
//! - `For`: a recursor bound to the fact it eliminates (`For<Recursor, Fact>`).
//! - Every substrate MAY depend on `Kernel`; `Kernel` MUST NOT depend on a
//!   substrate, a product, a store or an Element.
//! - `Kernel` MUST stay free of I/O, redb, Tauri, syn/OXC and proc-macro
//!   tokens; primitives only.
//! - `Shape`, `Group` and `Position` project their counts through the canonical
//!   `Carrier::ContainerCount` (1 Container = 1 C); the canonical
//!   Container/Carrier row algebra lives in `Substrate/Carrier`.
//!
//! ## Limits
//!
//! - Declaration file: `Identity`, `Fix`, `Group`, `Carried`, `Lens`,
//!   `Refusal`, `Position`, `Shape`, `Optional`, `Algebra`, `Coalgebra`,
//!   `Recursor` and `For` own the behaviour and their refusals; all planned
//!   Kernel names are extracted.
//! - No product, store, Element or author names; no runtime services.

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

pub mod Algebra;

pub mod Carried;

pub mod Coalgebra;

pub mod Optional;

pub mod Fix;

pub mod For;

pub mod Group;

pub mod Identity;

pub mod Lens;

pub mod Position;

pub mod Recursor;

pub mod Refusal;

pub mod Shape;
