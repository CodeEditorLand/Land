//! # Syntactic::TypeScript::Model::Value::ImplPartialEq: ImplPartialEq

impl PartialEq for super::Enum {

	fn eq(&self, Other:&Self) -> bool {
		match (self, Other) {
			(Value::String(A), Value::String(B)) => A == B,

			(Value::Number(A), Value::Number(B)) => A == B,

			(Value::Bool(A), Value::Bool(B)) => A == B,

			(Value::Null, Value::Null) => true,

			(
				Value::Array(A)
				| Value::Array_Inline(A)
				| Value::InlineArray(A),

				Value::Array(B)
				| Value::Array_Inline(B)
				| Value::InlineArray(B),
			) => A == B,

			(
				Value::Object(A)
				| Value::Object_Compact(A)
				| Value::Object_Spaced(A)
				| Value::InlineObject(A)
				| Value::InlineObject_Optional(A),

				Value::Object(B)
				| Value::Object_Compact(B)
				| Value::Object_Spaced(B)
				| Value::InlineObject(B)
				| Value::InlineObject_Optional(B),
			) => A == B,

			(Value::AsConst(A), Value::AsConst(B)) => A == B,

			(Value::Satisfies(A, TA), Value::Satisfies(B, TB)) => {
				A == B && TA == TB
			},

			(Value::Reference(A), Value::Reference(B)) => A == B,

			(
				Value::Call { Name: A, Generic: GA, Args: AA },

				Value::Call { Name: B, Generic: GB, Args: AB },
			) => A == B && GA == GB && AA == AB,

			(Value::Raw(A), Value::Raw(B)) => A == B,

			(Value::Union(A), Value::Union(B)) => A == B,

			_ => false,
		}
	}
}

use std::collections::BTreeSet;

use crate::TypeScript::Model::Value::Enum as Value;
