//! # Syntactic::TypeScript::Emit::String::Quote: choose the quote style

/// Render one string as a JavaScript string literal with the chosen quote.
pub fn Fn(Text: &str, Single: bool) -> String {
	let mut Codegen = Codegen::new();

	if Single {
		Codegen = Codegen.with_options(CodegenOptions {
			single_quote: true,
			..CodegenOptions::default()
		});
	}

	Codegen.print_string(Text);

	Codegen.into_source_text()
}

use oxc_codegen::{Codegen, CodegenOptions};
