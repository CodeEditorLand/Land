//! # Hosted::ErrorTaxonomy::Message: message template rendering and field schemas
//!
//! ## Contract
//!
//! - `Render_Template::Fn` fills `{Placeholder}` names from `Values`; missing
//!   names stay verbatim.
//! - `Render_Message::Fn` fills one entry's default template.
//! - `Template_Placeholders::Fn`, `Field_Names::Fn` and `Field_Required::Fn`
//!   expose the distinct placeholders, entry schema names and required-field
//!   test in first-seen order.
//!
//! ## Limits
//!
//! - Pure text; templates are never the identity of an error.

pub mod Field_Names;

pub mod Field_Required;

pub mod Render_Message;

pub mod Render_Template;

pub mod Template_Placeholders;
