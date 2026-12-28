//! # Lexeme::Test::Pipe::A_Shape_Step_In_A_Call_Pipe_Equals_The_Shape: shape pipe equality
//!
//! ## Contract
//!
//! - `Param |> Texted("commandID", "")` expands to the same tokens as
//!   `Texted(Param, "commandID", "")`.

#[test]
fn Fn() {

	assert_eq!(
		Expand_Pipeline(r#"Param |> Texted("commandID", "")"#),

		Expand(r#"Texted(Param, "commandID", "")"#)
	);
}

use crate::Test::Support::{
	Expand::Fn as Expand,
	Expand_Pipeline::Fn as Expand_Pipeline,
};
