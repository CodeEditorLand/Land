//! # Lexical::Test::Support::Fold: Fold one named shape from a block written as source.

pub fn Fn(Source: &str, Name: &str) -> Result<String, String> {
	let Wrapped = format!("L! {{\n{Source}\n}}");

	let Table = Compile::Fn::Fn(&Wrapped)?;

	let Some(Found) = Table.Body.Shape.iter().find(|Each| Each.Name == Name)
	else {
		return Err(format!("no shape `{Name}`"));
	};

	Ok(Render::Text::Fn(&Found.Template))
}

use crate::{Lexeme::Render, Pipeline::Compile};
