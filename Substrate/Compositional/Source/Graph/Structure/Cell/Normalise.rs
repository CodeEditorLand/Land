//! # Graph::Structure::Cell::Normalise: Cell::Normalise

/// The cell row with ports and attributes in canonical order.
pub fn Fn(Cell:&super::Struct) -> super::Struct {

	let mut Out = Cell.clone();

	Out.Body.Ports.sort_by(|Left, Right| {
		(
			Left.Body.Name.as_str(),

			Left.Body.Direction,

			Left.Body.Kind,
		)
			.cmp(&(
				Right.Body.Name.as_str(),

				Right.Body.Direction,

				Right.Body.Kind,
			))
	});

	Out.Body.Attributes.sort_by(|Left, Right| {
		(Left.Body.Name.as_str(), Left.Body.Value.as_str())
			.cmp(&(Right.Body.Name.as_str(), Right.Body.Value.as_str()))
	});

	Out
}
