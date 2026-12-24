//! # Lexical::Test::Table::Support::CompileSource

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::Pieces::Fn as Pieces;

pub fn Fn(Source:&str) -> Table::Struct {
	Compile::Fn::Fn(&format!("L! {{\n{Source}\n}}")).expect("compiles")
}
