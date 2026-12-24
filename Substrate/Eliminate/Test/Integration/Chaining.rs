//! # Eliminate::Test::Integration::Chaining: categorized integration test leaves
//!
//! Schema index: declares the integration test leaves under `Chaining/`; each
//! leaf owns one test.

#[path = "Chaining/Chain.rs"]
mod Chain;

#[path = "Chaining/MtimeChain.rs"]
mod MtimeChain;

#[path = "Chaining/ClosureCaptureKept.rs"]
mod ClosureCaptureKept;

#[path = "Chaining/ClosureLocal.rs"]
mod ClosureLocal;

#[path = "Chaining/NestedScope.rs"]
mod NestedScope;

#[path = "Chaining/Shadow.rs"]
mod Shadow;
