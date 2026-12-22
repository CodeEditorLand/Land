//! # Hosted::TS::DocBlock: renders a multi-line /**
//!
//! ## Contract
//!
//! - `Fn(<Lines>) -> String`: renders a multi-line `/** ... */` doc comment
//!   from its lines.
//!
//! ## Limits
//!
//! - Pure string builder: no parsing or validation of the TypeScript it
//!   receives.

/// Renders a multi-line `/** ... */` doc comment from its lines.
pub fn Fn(Lines:&[String]) -> String {

	match Lines.split_first() {
		Some((First, Rest)) => {
			let mut Out = format!("/** {First}");

			for Line in Rest {
				Out.push_str(&format!("\n * {Line}"));
			}

			Out.push_str(" */");

			Out
		},

		None => "/** */".to_string(),
	}
}
