//! # Split: separate atoms from shapes
//!
//! ## What this is
//!
//! One pass over the parsed declarations: atoms are copied out as owned
//! values, shapes keep their declaration order because that order assigns the
//! stable `ID` of each shape row.
//!
//! ## Why it exists
//!
//! The folder needs atoms and shapes in separate lookup lists, and the
//! descriptor table needs the shapes in declaration order. Doing both in one
//! function means the order can never diverge between the emitter and the
//! row table.
//!
//! ## What it refuses
//!
//! - An atom with a pipe body: atoms are one-step templates by grammar, so
//!   reaching a pipe here is unreachable.

use crate::Declaration::{Body, Declaration};

/// Split the parsed items into the atoms and the shapes (in `ID` order).
pub(crate) fn Fn(
	Entry:&[Declaration],
) -> (Vec<Declaration>, Vec<&Declaration>) {
	let Atom:Vec<Declaration> = Entry
		.iter()
		.filter(|Each| Each.Is_Atom)
		.map(|Each| {
			Declaration {
				Is_Atom:true,

				Name:Each.Name.clone(),

				Parameter:Each.Parameter.clone(),

				Body:match &Each.Body {
					Body::Template(Template) => {
						Body::Template(Template.clone())
					},

					Body::Pipe(_) => unreachable!(),
				},
			}
		})
		.collect();

	let Shape:Vec<&Declaration> =
		Entry.iter().filter(|Each| !Each.Is_Atom).collect();

	(Atom, Shape)
}
