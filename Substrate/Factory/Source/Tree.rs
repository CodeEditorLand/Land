//! # Factory::Tree: expand one authored tree into an output tree
//!
//! ## Contract
//!
//! - `Tree` MUST walk a crate's authored directory, compile its local `L!`
//!   blocks, expand every `.rs` through `Expand`, and copy every other file
//!   byte for byte mirroring relative paths.
//! - An unreadable directory/file, uncompilable local block or failed expansion
//!   MUST be returned with the path.
//!
//! ## Limits
//!
//! - Called through `Factory::Build`; output is ordinary Rust plus assets in
//!   `$OUT_DIR/Factory/`.
//! - No `Expand` command; Cargo/rust-analyzer run build scripts.
//!
//! Schema index: this file declares its children and holds no definition of its
//! own.

pub mod Crate;

pub mod Locals;

pub mod Out;

pub mod OutWith;

pub mod StripInner;

pub mod Summary;

pub mod Walk;
