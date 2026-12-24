//! # Eliminate::Test::Syntactic::Special: categorized test leaves
//!
//! Schema index: declares the test leaves under `Special/`; each leaf owns one
//! test.

#[path = "Special/AlreadyMinimalReturnsNone.rs"]
pub mod AlreadyMinimalReturnsNone;

#[path = "Special/EmptyFnNoCrash.rs"]
pub mod EmptyFnNoCrash;

#[path = "Special/Idempotent.rs"]
pub mod Idempotent;

#[path = "Special/AttributedLetInlinedWhenOptIn.rs"]
pub mod AttributedLetInlinedWhenOptIn;

#[path = "Special/AttributedLetKeptByDefault.rs"]
pub mod AttributedLetKeptByDefault;
