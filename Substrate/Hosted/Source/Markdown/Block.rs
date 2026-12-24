//! # Hosted::Markdown::Block: block-level Markdown composition
//!
//! ## Contract
//!
//! - Declares the leaves: `Heading`, `Paragraph`, `Bullet`, `CodeBlock`,
//!   `FenceBody`, `Document` and `Comment` (`Fn`).
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.
//!
//! Schema index: `Block` declares its child modules.

pub mod Bullet;

pub mod CodeBlock;

pub mod Comment;

pub mod Document;

pub mod FenceBody;

pub mod Heading;

pub mod Paragraph;
