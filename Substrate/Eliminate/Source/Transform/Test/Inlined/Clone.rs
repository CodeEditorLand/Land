//! # Eliminate::Transform::Test::Inlined::Clone: categorized test leaves
//!
//! Schema index: declares the test leaves under `Clone/`; each leaf owns one
//! test.

#[path = "Clone/DisplayCloneInlinedWhenOriginalNotMoved.rs"]
pub mod DisplayCloneInlinedWhenOriginalNotMoved;

#[path = "Clone/CloneCrossesBorrowMethodOnBase.rs"]
pub mod CloneCrossesBorrowMethodOnBase;

#[path = "Clone/CloneCrossesEffectfulStatement.rs"]
pub mod CloneCrossesEffectfulStatement;
