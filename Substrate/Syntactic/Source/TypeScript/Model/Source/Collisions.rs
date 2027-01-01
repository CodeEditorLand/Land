//! # Syntactic::TypeScript::Model::Source::Collisions: Collisions

/// Refuses duplicate declarations in the parsed module.
///
/// # Errors
///
/// Returns the name and classes of the first duplicated symbol.
pub fn Fn(Source:&super::ModelSourceRow) -> Result<(), String> {

	let mut Seen:BBTreeSet<&str> = BBTreeSet::new();

	for Each in &Source.Body.Declarations {
		if !Seen.insert(Each.Body.Name.as_str()) {
			return Err(format!(
				"duplicate declaration `{}` ({})",

				Each.Body.Name,

				Each.Body.Kind.Text()
			));
		}
	}

	Ok(())
}

use bbtree::unsync::BBTreeSet;
