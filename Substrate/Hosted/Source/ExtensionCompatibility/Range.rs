//! # Hosted::ExtensionCompatibility::Range: npm-style version ranges and placement ordering
//!
//! ## Contract
//!
//! - `Satisfies::Fn(Range, Version) -> Option<bool>`: whether `Version`
//!   satisfies the npm-style `Range`, or `None` when either cannot be
//!   interpreted.
//! - `Normalize_Range::Fn(Range) -> String`: a trimmed range; an empty range is
//!   unconstrained (`*`).
//! - `Accepts::Fn(Range, Option<Version>) -> bool`: whether `Range` accepts the
//!   installed version; an unparseable range or an unversioned package is
//!   accepted conservatively.
//! - `Exact_Pin::Fn(Range, Version) -> bool`: whether `Range` is the exact
//!   installed version after trimming a leading `=` or `v`, so a prerelease pin
//!   prefers the exact suffix over another with the same numeric core.
//! - `Version_Order::Fn(&str, &str) -> Ordering`: placement candidate ordering
//!   keeping the existing contract for prerelease pins and build metadata.
//! - `Parse` owns the private range vocabulary and helpers: `Range_Version`,
//!   `Prim`, `Parse_Range_Host`, `Range_Alternative`, `Range_Check`,
//!   `Range_Components`, `Range_Expand` and `Range_Split_Op`.
//!
//! ## Limits
//!
//! - The grammar does not model `!=`, `npm:` aliases, tags or
//!   `workspace:`/`file:` specs; those remain `None` in `Satisfies`.
//! - A prerelease/build suffix is ignored by range checks and by the numeric
//!   core of `Version_Order`, matching the existing placement contract.

pub mod Accepts;

pub mod Exact_Pin;

pub mod Normalize_Range;

pub mod Parse;

pub mod Satisfies;

pub mod Version_Order;
