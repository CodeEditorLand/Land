//! # LibraryStore::Inventory::Join::Shapes_From_Schemas: one `S2Shape` per schema declaration: interfaces, types and classes become `Shape`, enums `Atom`; arity is the member count, cover/path the level-4 cell

/// One `S2Shape` per schema declaration: interfaces/types/classes become
/// `Shape`, enums become `Atom`; arity is the member count, the cover/path is
/// the name's level-4 cell, the emit digest is the declaration's identity.
pub fn Fn(Schemas: &[Schema::Type]) -> Vec<S2::Family::Shape::Type> {
	let mut Out: Vec<S2::Family::Shape::Type> = Vec::new();

	for Each in Schemas {
		let Kind = match Each.Kind.as_str() {
			"enum" => "Atom",

			_ => "Shape",
		};

		let Emit = Operational::Seal::Digest::Fn(&[
			&Each.ID,
			&Each.Name,
			Each.SourceSHA256.as_deref().unwrap_or(""),
		]);

		let Cell =
			Spatial::Cell::Embed::Key_Of_Path::Fn(&[&Each.Module, &Each.Name])
				.unwrap_or_else(|_| {
					Spatial::Cell::Embed::Key_Of::Fn(&Each.Name, 4)
				});

		let mut Shape = S2::Family::Shape::Type {
			Arity: Each.Members.len() as u16,

			Digest: String::new(),

			Emit_Digest: Emit,

			ID: format!("S2Shape/{}", Each.Name),

			Kind: String::from(Kind),

			Name: Each.Name.clone(),

			Path: Cell.clone(),

			Region: Cell.clone(),

			Status: String::from("Draft"),
		};

		Shape.Digest = S2::Family::Shape::Digest_For::Fn(&Shape);

		Out.push(Shape);
	}

	Out.sort_by(|A, B| A.ID.cmp(&B.ID));

	Out
}

use super::*;
