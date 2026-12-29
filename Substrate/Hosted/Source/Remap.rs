//! # Hosted::Remap: reusable keyed remap and reindex algebra
//!
//! ## Contract
//!
//! - `RemapDescriptor` and `EntryDescriptor` are pure key/value projections
//!   with typed `ProjectError` failures and conservative `Is_Affine` answers.
//! - `KeepKey`, `MapKey`, `Compose`, `ComponentProduct`, `Permute`, `Widen`,
//!   `Project`, `AffinePacking`, `MonotoneAffine`, `ContiguousModulo`,
//!   `FullRankAffine` and `BitSwizzle` are the closed descriptor family.
//! - `StructuralInjectivity` proves a descriptor's injectivity structurally;
//!   `Verified` is the unforgeable token for that proof, while `Scanned` binds
//!   a runtime `VerifyInjectivity` scan to the exact borrowed entries.
//! - `Combine`, `FoldOrder`, `CollisionPolicy`, `Truncate`, `SortGroup`,
//!   `ReduceTree`, `FoldCanonical`, `FoldGrouped` and `GroupByKey` own the
//!   deterministic collision policy and fold path; no path overwrites silently,
//!   and `LastWinsSequential` is explicit sequential compatibility.
//! - `Layout` and `DenseView` own checked dimensions, strides, offset, length
//!   and borrowed zero-copy access.
//! - `Parallel` owns the safe parallel entry points and reuses
//!   `Hosted::Execution::Rayon`; it adds no executor, pool builder or
//!   dependency.
//!
//! ## Limits
//!
//! - Core files contain no rayon, thread pool, executor or unsafe code.
//!   `Parallel` is the native-gated rayon layer with a `None`/wasm sequential
//!   fallback; Remap's own `#![forbid(unsafe_code)]` covers Remap and its
//!   Parallel child.
//! - No boundary error codes; callers convert `RemapError` through
//!   `Hosted::ErrorTaxonomy` or `Hosted::Diagnostic` at a wire boundary.
//! - No high-level dispatcher or owned view adapter in this slice; those remain
//!   later phases.
//!
//! Schema index: this file declares its children and owns no definition of its
//! own.

#![forbid(unsafe_code)]

pub mod Key;

pub mod Entry;

pub mod ProjectError;

pub mod RemapDescriptor;

pub mod EntryDescriptor;

pub mod LiftKeyMap;

pub mod WidenBy;

pub mod KeepKey;

pub mod MapKey;

pub mod Compose;

pub mod ComponentProduct;

pub mod Permute;

pub mod Widen;

pub mod Project;

pub mod AffinePacking;

pub mod MonotoneAffine;

pub mod ContiguousModulo;

pub mod FullRankAffine;

pub mod BitSwizzle;

pub mod Layout;

pub mod DenseView;

pub mod StructuralProof;

pub mod RefusalReason;

pub mod RepairHint;

pub mod Refusal;

pub mod StructuralInjectivity;

pub mod Verified;

pub mod Scanned;

pub mod VerifyInjectivity;

pub mod Collision;

pub mod RemapError;

pub mod Combine;

pub mod AssociativeCombine;

pub mod CommutativeCombine;

pub mod FoldOrder;

pub mod CollisionPolicy;

pub mod Truncate;

pub mod Grouped;

pub mod SortGroup;

pub mod FoldGrouped;

pub mod FoldCanonical;

pub mod GroupByKey;

pub mod ReduceTree;

pub mod Parallel;
