//! # Eliminate::Stage::TypeScript::Edit::DeclaratorRange: the byte range of one declarator

/// The byte range of one declarator inside a multi-declarator statement,
/// including its separator comma.
pub(in crate::Stage::TypeScript) fn Fn(
	Source:&str,

	Span:Span,
) -> Option<(usize, usize)> {

	let Bytes = Source.as_bytes();

	let Start = Span.start as usize;

	let End = Span.end as usize;

	let mut After = End;

	while After < Bytes.len() && (Bytes[After] == b' ' || Bytes[After] == b'\t')

	{
		After += 1;
	}

	match After < Bytes.len() && Bytes[After] == b',' {
		true => {
			After += 1;

			while After < Bytes.len()

				&& (Bytes[After] == b' ' || Bytes[After] == b'\t')

			{
				After += 1;
			}

			return Some((Start, After));
		},

		false => {},
	}

	let mut Before = Start;

	while Before > 0
		&& (Bytes[Before - 1] == b' ' || Bytes[Before - 1] == b'\t')

	{
		Before -= 1;
	}

	match Before > 0 && Bytes[Before - 1] == b',' {
		true => Some((Before - 1, End)),

		false => None,
	}
}

use Syntactic::TypeScript::Oxc::Span;
