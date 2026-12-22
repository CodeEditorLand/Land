//! # Hosted::Rust::ConstTable: a public const slice of rows
//!
//! ## Contract
//!
//! - `Fn(<Name>, <Type>, <Rows>) -> String`: `pub const <Name>: &[<Type>] = &[
//!   ... ];` with the rows indented one tab, each row comma-terminated.
//! - `MUST` add a trailing comma only to rows that do not already end with one
//!   (mechanism: the `trim_end().ends_with(',')` check).
//!
//! ## Limits
//!
//! - Does not validate the name, type or rows.
//! - Indents rows one tab through `Indent::Fn`.

/// Renders a public const slice of rows, indented one tab, each row
/// comma-terminated.
pub fn Fn(Name:&str, Type:&str, Rows:&[String]) -> String {

	let Entries:Vec<String> = Rows
		.iter()
		.map(|Row| {
			match Row.trim_end().ends_with(',') {
				true => Row.clone(),

				false => format!("{Row},"),
			}
		})
		.collect();

	let Body = super::Indent::Fn(&Entries.join("\n"), 1);

	format!("pub const {Name}:&[{Type}] = &[\n{Body}\n];")
}
