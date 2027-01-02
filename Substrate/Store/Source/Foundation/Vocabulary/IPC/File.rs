//! # Store::Foundation::Vocabulary::IPC::File: the `file` wire methods
//!
//! ## Contract
//!
//! - Declares the leaves of the `File` IPC namespace category; each leaf holds
//!   one nameless `Const` naming its exact wire string.
//!
//! ## Limits
//!
//! - A channel wire `Const` mirrors `Common::IPC::Channel` (parent `IPC`
//!   contract); a non-channel method states its owner in the item
//!   documentation.

pub mod Clone_File;
pub mod Close;
pub mod Copy;
pub mod Delete;
pub mod Exists;
pub mod Mkdir;
pub mod Move;
pub mod Open;
pub mod Read;
pub mod Read_Binary;
pub mod Read_File;
pub mod Readdir;
pub mod Realpath;
pub mod Rename;
pub mod Stat;
pub mod Unwatch;
pub mod Watch;
pub mod Write;
pub mod Write_Binary;
pub mod Write_File;
