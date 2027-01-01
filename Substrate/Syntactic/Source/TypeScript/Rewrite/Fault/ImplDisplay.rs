//! # Syntactic::TypeScript::Rewrite::Fault::ImplDisplay: display for rewrite faults

impl fmt::Display for super::RewriteFaultEnum {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Parse(Diagnostics) => {
				let First = Diagnostics
					.first()
					.map(|Each| Each.Body.Message.as_str())
					.unwrap_or("unknown parse error");

				write!(
					Form,

					"TypeScript rewrite refused: source does not parse: {First}"
				)
			},

			Fault::Refusal(Why) => {
				write!(Form, "TypeScript rewrite refused: {Why:?}")
			},

			Fault::Missing(What) => {
				write!(Form, "TypeScript rewrite refused: {What} was not found")
			},

			Fault::Emit(Why) => {
				write!(Form, "TypeScript rewrite refused: {Why}")
			},
		}
	}
}

impl std::error::Error for super::RewriteFaultEnum {}

use std::fmt;

use crate::TypeScript::Rewrite::Fault::RewriteFaultEnum as Fault;
