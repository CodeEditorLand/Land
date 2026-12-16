//! # Store::Bin: the two calls a shell build can make
//!
//! ## What this is
//!
//! `store publish <store> <Element> <Kind> <At> [Variant]` - the write half,
//! callable from a build script that is not Rust. `store ask <store>` lists
//! what the store holds.
//!
//! ## Why it exists
//!
//! A Rust Element calls `Store::Publish::Fn` in-process. Sky, Worker and Cocoon
//! are driven by `pnpm` and shell, so without a tool they could not publish at
//! all - and the daisy chain would stop at the first non-Rust Element.
//!
//! ## What it refuses
//!
//! - Fewer arguments than the call needs: usage on stderr, exit 2 - a tool that
//!   guesses its arguments is a tool that publishes the wrong thing.
//! - An unknown subcommand: refused by name rather than defaulting to a read.
//! - An absent address: `Publish` refuses it, and the exit code is non-zero so
//!   a build script stops instead of continuing with a lie.

#![allow(
	non_snake_case,
	non_camel_case_types,
	non_upper_case_globals,
	dead_code
)]

include!(concat!(env!("OUT_DIR"), "/Factory/Bin.rs"));
