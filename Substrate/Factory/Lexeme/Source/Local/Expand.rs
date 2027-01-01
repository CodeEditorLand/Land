//! # Lexeme::Local::Expand: parse and expand one local lexeme call
//!
//! ## Contract
//!
//! - `Fn(<Stream>) -> Result<Stream, String>` parses `Name, Body`, resolves the
//!   local table by name and expands the body through `Table::Expand::Fn`.

/// Parse and expand one local lexeme call.
pub(super) fn Fn(Stream:Stream) -> Result<Stream, String> {

	let Request:Request = syn::parse2(Stream).map_err(|Why| Why.to_string())?;

	let Table = Local_Table::Fn(&Request.Name.to_string())?;

	let Pieces = From_Stream(Request.Body);

	let Output = Expand_Table(&Table, &Pieces)?;

	Ok(To_Stream(&Output))
}

use proc_macro2::TokenStream as Stream;

use Lexical::Lexeme::Piece::Convert::{
	From_Stream::Fn as From_Stream,
	To_Stream::Fn as To_Stream,
};

use Lexical::Pipeline::Table::Expand::Fn as Expand_Table;

use super::{Local_Table, Request::LocalRequestRow as Request};
