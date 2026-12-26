//! # Lexeme::Test::Pipe::A_Pipe_Of_Atoms_Equals_The_Shape: atom pipe equality
//!
//! ## Contract
//!
//! - `Param |> Key("commandId") |> Texted |> Or("")` expands to the same tokens
//!   as `Texted(Param, "commandId", "")`.

#[test]
fn Fn() {

	assert_eq!(
		Expand_Pipeline(r#"Param |> Key("commandId") |> Texted |> Or("")"#),

		Expand(r#"Texted(Param, "commandId", "")"#)
	);
}

use crate::Test::Support::{
	Expand::Fn as Expand,
	Expand_Pipeline::Fn as Expand_Pipeline,
};
