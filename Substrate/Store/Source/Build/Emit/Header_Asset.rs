//! # LibraryStore::Build::Emit::Header_Asset: strips the fence from a documented header asset (a `.md` file holding one fenced `rust` block); the header ends with one newline

/// Strips the fence from a documented header asset (a `.md` file holding one
/// fenced `rust` block); the header ends with one newline.
pub fn Fn(Text: &str) -> String { Hosted::Markdown::Block::FenceBody::Fn(Text) }

use super::*;
