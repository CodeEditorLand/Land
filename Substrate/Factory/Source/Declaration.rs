//! # Factory::Declaration: generic authored declarations
//!
//! ## Contract
//!
//! - `Declare! { Kind Name { Field: value, ... } }` MUST parse into owned
//!   `Declaration::Struct` records; kinds and field names stay open.
//! - A block not `Kind Name { ... }` MUST be refused with the expected shape; a
//!   field not `Name: value` MUST be refused with its position.
//!
//! ## Limits
//!
//! - Pure data; no domain words known here.
//! - A provider or build adapter maps records to the consumer model.
//! - Source that cannot be lexed as Rust tokens: returned with the lexer's
//!   message.
//!
//! Schema index: this file holds `Declaration::Struct` and declares its
//! children.

pub mod All;

pub mod Binding;

pub mod Collect;

pub mod ErrorDeclaration;

pub mod Errors;

pub mod Parse;

pub mod ParseFields;

pub mod Unquote;

/// One authored declaration: an open kind, a name and its fields.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Struct {

	pub Kind:String,

	pub Name:String,

	pub Field:Vec<Binding::Struct>,
}
