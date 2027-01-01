//! # Style::Keys::Sort: sort every collected container
//!
//! ## Contract
//!
//! - `Fn(Source, Comments, Containers) -> String` MUST sort every collected
//!   container, nested ones included, through `Attach_Comments::Fn` and
//!   `Rewrite_Range::Fn`.
//!
//! ## Limits
//!
//! - A container with fewer than two entries is left alone.

pub mod Attach_Comments;

pub mod Rewrite_Container;

pub mod Rewrite_Range;

/// Sort every collected container, nested ones included.
pub fn Fn(
	Source: &str,

	Comments: &[(usize, usize)],

	mut Containers: Vec<super::Object_Literal::KeysObject_Literal>,
) -> String {
	for Each in &mut Containers {
		Attach_Comments::Fn(Source, Comments, &mut Each.Entries);
	}

	Containers.retain(|Each| Each.Entries.len() >= 2);

	Containers.sort_by_key(|Each| Each.Entries[0].Start);

	match Containers.is_empty() {
		true => Source.to_string(),

		false => Rewrite_Range::Fn(Source, 0, Source.len(), &Containers),
	}
}
