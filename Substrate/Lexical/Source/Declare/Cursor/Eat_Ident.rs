//! # Lexical::Declare::Cursor::Eat_Ident: Eat_Ident

impl<'a> super::DeclareCursor<'a> {
	/// Consume the next piece when it is the named identifier.
	pub fn Eat_Ident(&mut self, Text: &str) -> bool {
		match self.Peek_Ident() {
			Some(Found) if Found == Text => {
				self.Index += 1;

				true
			},

			_ => false,
		}
	}
}
