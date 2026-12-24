//! # Hosted::Test::Markdown: markdown block and document composition
//!
//! ## Contract
//!
//! - `Markdown::Block::Heading::Fn(<Level>, <Text>)` MUST clamp the level to at
//!   most 6 `#` characters and render `#`-prefixed text.
//! - `Markdown::Block::Paragraph::Fn(<Text>)` MUST trim surrounding whitespace
//!   and keep interior newlines.
//! - `Markdown::Block::Bullet::Fn(<Items>)` MUST render one `- <Item>` line per
//!   item.
//! - `Markdown::Block::CodeBlock::Fn(<Language>, <Code>)` MUST fence the code
//!   with triple backticks, trim trailing blank lines and label the fence with
//!   `<Language>`.
//! - `Markdown::Block::FenceBody::Fn(<Text>)` MUST strip a leading fenced
//!   opening line and trailing closing fence, preserving one trailing newline.
//! - `Markdown::Block::Document::Fn(<Blocks>)` MUST join non-empty blocks with
//!   a blank line and end with a newline; an empty block list or a
//!   whitespace-only paragraph MUST produce the empty string.
//!
//! ## Limits
//!
//! - Only the listed block kinds and sample texts are asserted; inline markup
//!   and escaping are not covered.
//! - No file or terminal output is tested.
//!
//! Because: generated documentation pages depend on these exact line breaks.
//!
//! Schema index: declares the category modules `Block` and `Table`; each leaf
//! owns one test.

#![allow(non_snake_case, non_camel_case_types, non_upper_case_globals)]

#[path = "Markdown/Block.rs"]
pub mod Block;

#[path = "Markdown/Table.rs"]
pub mod Table;
