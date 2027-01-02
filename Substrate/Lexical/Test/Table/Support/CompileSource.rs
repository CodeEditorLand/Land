//! # Lexical::Test::Table::Support::CompileSource: compile table source wrapped in `L! { ... }`

pub fn Fn(Source: &str) -> Table::PipelineTable {
	Compile::Fn::Fn(&format!("L! {{\n{Source}\n}}")).expect("compiles")
}

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::Pieces::Fn as Pieces;
