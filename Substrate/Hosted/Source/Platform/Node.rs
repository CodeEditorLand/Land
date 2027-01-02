//! # Hosted::Platform::Node: the one SideCar-vendored Node runtime layout and scanner
//!
//! ## Contract
//!
//! - `Executable::Fn(Node_Root, Version)`: the host Node binary under
//!   `<Node_Root>/<Version>/bin/node` on Unix or
//!   `<Node_Root>/<Version>/node.exe` on Windows.
//! - `Installed::Fn(Node_Root)`: the numeric major directories under
//!   `Node_Root` holding the host executable, ascending and duplicate-free; a
//!   non-numeric directory or a directory without the binary is ignored.
//! - `Select_Vendored::Fn(Node_Root, Binary)`: the highest-sorting version
//!   directory under `Node_Root` holding `<version>/bin/<Binary>` or
//!   `<version>/<Binary>` directly (the Windows distribution layout).
//! - `Version_Key::Fn(Name)`: order version directory names by their leading
//!   numeric component, falling back to lexical order.
//!
//! ## Limits
//!
//! - Layout and selection only: callers own the Node root (SideCar's crate root
//!   vs the Land root), refusal text, env/PATH precedence and download policy.

pub mod Executable;

pub mod Installed;

pub mod Select_Vendored;

pub mod Version_Key;
