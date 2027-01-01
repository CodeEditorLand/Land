//! # Constructive::Registry::Fixpoint::Settlement::Settlement_Template: the unexpanded receipt

/// The settlement receipt as an unexpanded store+walker: `Table!` with the
/// per-file row counts and digests.
pub fn Fn(Files:&[(String, usize, String)]) -> Result<String, String> {

	let List = Files
		.iter()
		.map(|(File, Count, Digest)| format!("{File}|{Count}|{Digest}"))
		.collect::<Vec<_>>()
		.join("\n");

	let Digest = Projective::File::Digest_Of::Fn(&List);

	let mut Text = Hosted::Text::Builder::TextBuilderRow::New();

	Text.Text(&Store::Build::Emit::Table_Header::Fn(
		"Settlement",

		"(&str, usize, &str)",

		"None",
	));

	Text.Line("Table! {");

	Text.Line("	Table = Settlement,");

	Text.Line("	Tuple = (&str, usize, &str),");

	Text.Line(&format!("	Digest = {:?},", Digest));

	Text.Line("	Lookup = None,");

	Text.Line("	Rows = [");

	for (File, Count, Each_Digest) in Files {
		Text.Line(&format!(
			"		({:?}, {}usize, {:?}),",

			File, Count, Each_Digest
		));
	}

	Text.Line("	],");

	Text.Line("}");

	Ok(Text.Finish())
}
