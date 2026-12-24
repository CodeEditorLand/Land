//! # LibraryStore::Build::Emit::Lookup_Source: the tokens of a registry lookup

use quote::quote;

/// Declare a registry emitter: `$Name(Rows)` renders `DIGEST` (over the
/// `|`-joined cells), `COUNT`, `ALL:&[$Tuple]` built from the column
/// expressions `$Columns` (evaluated with `Each` in scope) and the extra
/// items `$Extra` (lookups). One declaration per registry replaces the
/// hand-written digest/count/quote boilerplate.
/// The tokens of a lookup, selected by the table's `Lookup` kind.
macro_rules! Lookup_Source {

	(Known) => {
		quote! {
			pub fn Known(Key:&str) -> bool {
				ALL.iter().any(|(Each, ..)| *Each == Key)
			}
		}
	};

	(Find) => {
		quote! {
			pub fn Find(Service:&str) -> Option<&'static (&'static str, usize, usize, usize, usize)> {
				ALL.iter().find(|Each| Each.0 == Service)
			}
		}
	};

	(For) => {
		quote! {
			pub fn For(Command:&str) -> impl Iterator<Item = &'static (&'static str, &'static str, &'static str, &'static str)> {
				ALL.iter().filter(move |Each| Each.0 == Command)
			}
		}
	};

	(None) => {
		quote! {}
	};
}

pub(crate) use Lookup_Source;
