//! # Hosted::ExtHostRPC: ExtHostRPC surface split and grouping
//!
//! ## Contract
//!
//! - Declares the leaves: `Split` (one surface as shape and optional method)
//!   and `Group` (surfaces grouped by shape with sorted, deduplicated methods).
//! - `MUST` recognise only the exact `ExtHostRPC/` prefix and one optional
//!   `/$<method>` segment (mechanism: `Split::Fn`).
//! - Refuses malformed, non-RPC or extra-segment surfaces with `None`/skipped
//!   entries (mechanism: `Option` and iterator filtering).
//!
//! ## Limits
//!
//! - Does not validate shape or method identifiers beyond the prefix and
//!   segment shape.
//! - `Group` returns only shape -> methods; callers keep the full surface names
//!   themselves when they need `ExtHostRPC/<Shape>/$<method>`.
//!
//! Schema index: `ExtHostRPC` declares its child modules.

pub mod Group;

pub mod Split;
