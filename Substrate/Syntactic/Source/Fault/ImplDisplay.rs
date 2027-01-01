//! # Syntactic::Fault::ImplDisplay: ImplDisplay

impl fmt::Display for super::SyntacticFaultEnum {

	fn fmt(&self, Form:&mut fmt::Formatter<'_>) -> fmt::Result {
		match self {
			Fault::Missing(At) => write!(Form, "source absent: `{At}`"),

			Fault::Read(Why) => write!(Form, "source unreadable: {Why}"),

			Fault::Unknown(Extension) => {
				write!(Form, "no parser for extension `{Extension}`")
			},

			Fault::Parse(Why) => write!(Form, "source does not parse: {Why}"),
		}
	}
}

use std::{fmt, path::Path};

use crate::Fault::SyntacticFaultEnum as Fault;
