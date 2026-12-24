//! # Eliminate::Test::Syntactic::Mountain::Await: categorized test leaves
//!
//! Schema index: declares the test leaves under `Await/`; each leaf owns one
//! test.

#[path = "Await/PayloadInlinesIntoAwaitCall.rs"]
pub mod PayloadInlinesIntoAwaitCall;

#[path = "Await/GuardBindingAcrossAwaitKept.rs"]
pub mod GuardBindingAcrossAwaitKept;

#[path = "Await/GuardMatchIntoAwaitArgumentKept.rs"]
pub mod GuardMatchIntoAwaitArgumentKept;

#[path = "Await/GuardChainIntoAwaitArgumentKept.rs"]
pub mod GuardChainIntoAwaitArgumentKept;

#[path = "Await/TypedProviderIntoAwaitReceiverInlined.rs"]
pub mod TypedProviderIntoAwaitReceiverInlined;
