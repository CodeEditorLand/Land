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

#[path = "File/Clone_File.rs"]
pub mod Clone_File;

#[path = "File/Close.rs"]
pub mod Close;

#[path = "File/Copy.rs"]
pub mod Copy;

#[path = "File/Delete.rs"]
pub mod Delete;

#[path = "File/Exists.rs"]
pub mod Exists;

#[path = "File/Mkdir.rs"]
pub mod Mkdir;

#[path = "File/Move.rs"]
pub mod Move;

#[path = "File/Open.rs"]
pub mod Open;

#[path = "File/Read.rs"]
pub mod Read;

#[path = "File/Read_Binary.rs"]
pub mod Read_Binary;

#[path = "File/Read_File.rs"]
pub mod Read_File;

#[path = "File/Readdir.rs"]
pub mod Readdir;

#[path = "File/Realpath.rs"]
pub mod Realpath;

#[path = "File/Rename.rs"]
pub mod Rename;

#[path = "File/Stat.rs"]
pub mod Stat;

#[path = "File/Unwatch.rs"]
pub mod Unwatch;

#[path = "File/Watch.rs"]
pub mod Watch;

#[path = "File/Write.rs"]
pub mod Write;

#[path = "File/Write_Binary.rs"]
pub mod Write_Binary;

#[path = "File/Write_File.rs"]
pub mod Write_File;
