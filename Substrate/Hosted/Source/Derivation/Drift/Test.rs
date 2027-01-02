//! # Hosted::Derivation::Drift::Test: Drift unit tests
//!
//! ## Contract
//!
//! - One leaf per test; `Scratch`, `Sample` and `Memory_Cache` build the
//!   shared fixtures; tests cover output, input, row and certificate drift,
//!   resolver propagation and cached certificate verification.
//!
//! ## Limits
//!
//! - Writes temporary scratch directories under the OS temp directory and
//!   removes them; pure comparisons stay in-memory.

mod Scratch;

mod Sample;

mod Memory_Cache;

mod Report_Fresh_Stale_Missing_And_Extra_Outputs;

mod Report_Stale_Missing_And_Extra_Rows;

mod Report_Stale_And_Missing_Inputs;

mod Accept_Fresh_Emit_And_Report_Drift_From_Certificate;

mod Resolve_Section_Certificate_And_Input_Rows;

mod Reuse_Cached_Certificate_Verification_And_Never_Record_Failure;

mod Emit_Held_Law_Rows_For_Closed_Drift_Families;
