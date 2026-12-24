//! # Lexical::Test::Table::Table_Merge_Lets_Local_Rows_Shadow_Base_By_Name

#[test]
fn Fn() {
	let Base = Compile_Source(
		r#"
		atom Base() = quote { base };
		atom Shared() = quote { base };
		shape Shared(X) = quote { base };
		shape Base_Only(X) = quote { #X };
	"#,
	);

	let Local = Compile_Source(
		r#"
		local V
		atom Local() = quote { local };
		atom Shared() = quote { local };
		shape Shared(X) = quote { local };
		shape Local_Only(X) = quote { #X };
	"#,
	);

	let Merged = Base.Merge(&Local);

	assert!(Merged.Local);

	assert_eq!(Merged.Name.as_deref(), Some("V"));

	let Atom_Names:Vec<&str> =
		Merged.Atom.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Atom_Names, vec!["Local", "Shared", "Base"]);

	assert_eq!(Render::Text::Fn(&Merged.Atom[1].Template), "local");

	let Shape_Names:Vec<&str> =
		Merged.Shape.iter().map(|Each| Each.Name.as_str()).collect();

	assert_eq!(Shape_Names, vec!["Shared", "Local_Only", "Base_Only"]);

	assert_eq!(Merged.Shape[0].ID, 1);

	assert_eq!(Merged.Shape[1].ID, 2);

	assert_eq!(Merged.Shape[2].ID, 3);

	assert_eq!(Render::Text::Fn(&Merged.Shape[0].Template), "local");
}

use proc_macro2::TokenStream;
use Lexical::{
	Lexeme::Render,
	Pipeline::{Compile, Expand, Table},
};

use crate::Support::Pieces::Fn as Pieces;
use crate::Support::CompileSource::Fn as Compile_Source;
