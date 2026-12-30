//! # CLI::Run::Table::Plan_Show: the `Plan_Show` verb
//!
//! ## Contract
//!
//! - `Fn(Arguments:&[String]) -> ()`: the `Plan_Show` verb handler; reads the
//!   argv-shaped `Arguments` built by `CLI::Run::Fn`.
//!
//! ## Limits
//!
//! - Owns one verb; the dispatcher is `CLI::Run::Fn`.

/// Print one plan row: its metadata and its text (`store plan-show <store>
/// <id>`).
pub fn Fn(Arguments:&[String]) {

	if Arguments.len() < 3 {
		super::super::super::Lifecycle::Usage::Fn();
	}

	let ID = &Arguments[2];

	match crate::Build::Plan::Read(std::path::Path::new(&Arguments[1])) {
		Ok(Rows) => {
			match Rows.into_iter().find(|Each| &Each.ID == ID) {
				Some(Each) => {
					println!("id\t{}", Each.ID);

					println!("schema\t{}", Each.Schema);

					println!("revision\t{}", Each.Revision);

					println!("digest\t{}", Each.Digest);

					println!("derivation\t{}", Each.Derivation);

					println!("{}", Each.Text);
				},

				None => {
					Compositional::Fatal!("store: no plan `{ID}`", 1);
				},
			}
		},

		Err(Why) => {
			Compositional::Fatal!("store: {Why}", 1);
		},
	}
}
