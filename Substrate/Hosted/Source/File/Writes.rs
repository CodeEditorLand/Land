//! # Hosted::File::Writes: file writes, copies and directory setup
//!
//! Router for the write children; each child owns its contract.

#[path = "Clear.rs"]
pub mod Clear;

#[path = "Copy.rs"]
pub mod Copy;

#[path = "CopyChanged.rs"]
pub mod CopyChanged;

#[path = "Ensure.rs"]
pub mod Ensure;

#[path = "Write.rs"]
pub mod Write;

#[path = "WriteAtomic.rs"]
pub mod WriteAtomic;

#[path = "WriteAtomicBytes.rs"]
pub mod WriteAtomicBytes;

#[path = "WriteAtomicStream.rs"]
pub mod WriteAtomicStream;

#[path = "WriteChanged.rs"]
pub mod WriteChanged;

#[path = "WriteChangedBytes.rs"]
pub mod WriteChangedBytes;

#[path = "Same.rs"]
pub mod Same;

#[path = "Transaction.rs"]
pub mod Transaction;
