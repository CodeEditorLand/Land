//! # Factory::Test::Support::ShapeRows: shape id and name rows from a table
//!
//! ## Contract
//!
//! - `Fn(<Table>) -> Vec<(u16, String)>` returns each shape's `(ID, Name)` in
//!   declaration order.

/// The shape `(ID, Name)` rows of one compiled table.
pub fn Fn(Table:&Table) -> Vec<(u16, String)> {

	Table.Body.Shape.iter().map(|Each| (Each.ID, Each.Name.clone())).collect()
}

use Lexical::Pipeline::Table::PipelineTable as Table;
