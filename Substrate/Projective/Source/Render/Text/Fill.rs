//! # Projective::Render::Text::Fill: substitute `{Field}` placeholders
//!
//! ## Contract
//!
//! - `Fn(Template, Row) -> Cell::Enum` MUST substitute `{Field}` placeholders
//!   from one record value; a missing or null field is `-`. A substituted JSON
//!   array or object makes the cell code.
//!
//! ## Limits
//!
//! - Unclosed placeholder keeps the rest of the template as auto text.

/// Substitute `{Field}` placeholders from one record value; a missing or null
/// field is `-`. A substituted JSON array or object makes the cell code.
pub(in crate::Render) fn Fn(
	Template:&str,

	Row:&serde_json::Value,
) -> super::super::Cell::Enum {

	let mut Out = Hosted::Text::Builder::Struct::New();

	let mut Code = false;

	let mut Rest = Template;

	while let Some(Open) = Rest.find('{') {
		Out.Text(&Rest[..Open]);

		let After = &Rest[Open + 1..];

		let Close = S!(Let_Some(After.find('}'), Close, {
			Out.Text(&Rest[Open..]);

			return super::super::Cell::Enum::Auto(Out.Finish());
		}));

		let Field = &After[..Close];

		if matches!(
			Row.get(Field),

			Some(serde_json::Value::Array(_))
				| Some(serde_json::Value::Object(_))
		) {
			Code = true;
		}

		Out.Text(&super::Value_Of::Fn(Row, Field));

		Rest = &After[Close + 1..];
	}

	Out.Text(Rest);

	match Code {
		true => super::super::Cell::Enum::Code(Out.Finish()),

		false => super::super::Cell::Enum::Auto(Out.Finish()),
	}
}
