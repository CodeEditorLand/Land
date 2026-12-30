//! # LibraryStore::Build::Emit::Terminal_Registry

/// Render the terminal-state registry from `LibraryStore::Lifecycle::Terminal`
/// rows as one shared `STRINGS` pool plus packed `u16` columns and a
/// `const fn Build_All` builder; the public `TERMINALS` and `Terminal`
/// declarations are pretty-printed through `Render_Header`.
pub fn Fn(Rows:&[crate::Lifecycle::Terminal::Type]) -> Result<String, String> {
	let mut Pool:Vec<String> = Vec::new();

	let mut IDs:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Owners:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Kinds:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Triggers:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Codes:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Gates:Vec<u16> = Vec::with_capacity(Rows.len());

	let mut Cleanups:Vec<String> = Vec::with_capacity(Rows.len());

	for Each in Rows {
		IDs.push(Intern(&mut Pool, &Each.ID));

		Owners.push(Intern(&mut Pool, &Each.Owner));

		Kinds.push(Intern(&mut Pool, &Each.Kind));

		Triggers.push(Intern(&mut Pool, &Each.Trigger));

		Codes.push(Intern(&mut Pool, &Each.Code));

		Gates.push(Intern(&mut Pool, &Each.Gate));

		let Steps:Vec<String> =
			Each.Cleanup.iter().map(|Step| Quote(Step)).collect();

		Cleanups.push(format!("&[{}]", Steps.join(", ")));
	}

	let Count = Rows.len();

	let mut Text = Render_Header::Fn(
		quote! {
			pub const TERMINALS:&[(&str, &str, &str, &str, &str, &[&str], &str)] = &Build_All();

			pub fn Terminal(ID:&str) -> Option<&'static (&'static str, &'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str)> {
				TERMINALS.iter().find(|Each| Each.0 == ID)
			}
		},
		&Header_Asset::Fn(Terminal_Header_Text::Const),
	)?;

	Text.push_str("\n/// Shared terminal registry string pool.\nconst STRINGS: &[&str] = &[\n");

	for Value in &Pool {
		let _ = writeln!(Text, "\t{},", Quote(Value));
	}

	Text.push_str("];\n\n");

	for (Name, Values) in [
		("TERMINAL_ID", &IDs),
		("TERMINAL_OWNER", &Owners),
		("TERMINAL_KIND", &Kinds),
		("TERMINAL_TRIGGER", &Triggers),
		("TERMINAL_CODE", &Codes),
		("TERMINAL_GATE", &Gates),
	] {
		let _ = write!(
			Text,
			"/// Packed column {Name} in row order.\nconst {Name}: &[u16] = &[\n"
		);

		Push_Column(&mut Text, Values);

		Text.push_str("];\n\n");
	}

	Text.push_str("/// Per-row cleanup steps in row order.\nconst TERMINAL_CLEANUP: &[&[&str]] = &[\n");

	for Value in &Cleanups {
		let _ = writeln!(Text, "\t{Value},");
	}

	Text.push_str("];\n\n");

	Text.push_str("const fn Text(Pool: &[&'static str], Column: &[u16], Index: usize) -> &'static str {\n\tPool[Column[Index] as usize]\n}\n\n");

	let Tuple = "(&'static str, &'static str, &'static str, &'static str, &'static str, &'static [&'static str], &'static str)";

	let _ = write!(
		Text,
		"const fn Build_All() -> [{Tuple}; {Count}] {{\n\tlet mut Rows: [{Tuple}; {Count}] = [(\"\", \"\", \"\", \"\", \"\", &[], \"\"); {Count}];\n\n\tlet mut Index = 0usize;\n\n\twhile Index < {Count} {{\n\t\tRows[Index] = (\n\t\t\tText(STRINGS, TERMINAL_ID, Index),\n\t\t\tText(STRINGS, TERMINAL_OWNER, Index),\n\t\t\tText(STRINGS, TERMINAL_KIND, Index),\n\t\t\tText(STRINGS, TERMINAL_TRIGGER, Index),\n\t\t\tText(STRINGS, TERMINAL_CODE, Index),\n\t\t\tTERMINAL_CLEANUP[Index],\n\t\t\tText(STRINGS, TERMINAL_GATE, Index),\n\t\t);\n\n\t\tIndex += 1;\n\t}}\n\n\tRows\n}}\n"
	);

	Ok(Text)
}

/// Quote one string as a Rust string literal.
fn Quote(Text:&str) -> String { format!("{Text:?}") }

/// Intern one string into the shared pool and return its `u16` index.
fn Intern(Pool:&mut Vec<String>, Text:&str) -> u16 {
	if let Some(Index) = Pool.iter().position(|Each| Each == Text) {
		return Index as u16;
	}

	Pool.push(Text.to_string());

	(Pool.len() - 1) as u16
}

/// Append one packed column, sixteen values per line.
fn Push_Column<T:std::fmt::Display>(Text:&mut String, Values:&[T]) {
	for Chunk in Values.chunks(16) {
		let Line:Vec<String> = Chunk.iter().map(|Each| Each.to_string()).collect();

		let _ = writeln!(Text, "\t{},", Line.join(", "));
	}
}

use std::fmt::Write as _;

use super::*;
