//! # Composite::Vocabulary::Export::Export::Check_List: Export::Check_List

impl Export {

	/// Check one list for empty and duplicate entries.
	pub(super) fn Check_List(
		ID:&str,

		Label:&str,

		List:&[String],
	) -> Result<(), String> {
		let mut Seen = bbtree::unsync::BBTreeSet::new();

		for Each in List {
			if Each.is_empty() {
				return Err(format!("export `{ID}` has an empty {Label}"));
			}

			if Each.contains(',')

				|| Each.contains('|')

				|| Each.contains('\n')

				|| Each.contains('\r')

			{
				return Err(format!(
					"export `{ID}` {Label} `{Each}` contains a delimiter"
				));
			}

			if !Seen.insert(Each.as_str()) {
				return Err(format!("export `{ID}` repeats {Label} `{Each}`"));
			}
		}

		Ok(())
	}
}

use super::ExportExport as Export;
