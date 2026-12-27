//! # Hosted::File::Writes: file writes, copies and directory setup
//!
//! Router for the write children; each child owns its contract.

#[path = "Clear.rs"]
pub mod Clear;

#[path = "Copy.rs"]
pub mod Copy;

#[path = "Ensure.rs"]
pub mod Ensure;

#[path = "Write.rs"]
pub mod Write;

#[path = "WriteAtomic.rs"]
pub mod WriteAtomic;

#[path = "WriteAtomicBytes.rs"]
pub mod WriteAtomicBytes;

#[path = "WriteChanged.rs"]
pub mod WriteChanged;

#[path = "WriteChangedAtomic.rs"]
pub mod WriteChangedAtomic;

#[path = "WriteChangedBytes.rs"]
pub mod WriteChangedBytes;

#[path = "Transaction.rs"]
pub mod Transaction;
