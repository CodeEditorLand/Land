//! # Syntactic::TypeScript::Emit::Fault::ImplDisplay: display for emission faults

impl fmt::Display for super::EmitFaultEnum {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Parse(Diagnostics) => {
				let First = Diagnostics
					.first()
					.map(|Each| Each.Body.Message.as_str())
												.unwrap_or("unknown parse error");

				write!(Form, "emitted expression does not parse: {First}")
			},

			Fault::Serialize(Why) => {
				write!(Form, "JSON emission refused: {Why}")
			},

			Fault::CSS(Why) => {
				write!(Form, "CSS string emission refused: {Why}")
			},
		}
	}
}

impl std::error::Error for super::EmitFaultEnum {}

use std::fmt;

use crate::TypeScript::Emit::Fault::EmitFaultEnum as Fault;
