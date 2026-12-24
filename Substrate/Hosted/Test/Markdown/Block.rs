//! # Hosted::Test::Markdown::Block: block and document composition cases
//!
//! ## Contract
//!
//! - `Composes_Blocks_Into_A_Document`: heading, paragraph, bullet, code block
//!   and document composition render the expected text.
//! - `Fence_Body_Strips_Opening_Line_And_Closing_Fence`:
//!   `Markdown::Block::FenceBody::Fn` strips the fence and keeps one trailing
//!   newline.
//! - `Document_Empty_Returns_Empty`: an empty block list and a whitespace-only
//!   paragraph produce the empty string.
//!
//! ## Limits
//!
//! - Nothing at this level: declaration file; each child owns its own contract.

#[path = "Block/Composes_Blocks_Into_A_Document.rs"]
pub mod Composes_Blocks_Into_A_Document;

#[path = "Block/Document_Empty_Returns_Empty.rs"]
pub mod Document_Empty_Returns_Empty;

#[path = "Block/Fence_Body_Strips_Opening_Line_And_Closing_Fence.rs"]
pub mod Fence_Body_Strips_Opening_Line_And_Closing_Fence;
