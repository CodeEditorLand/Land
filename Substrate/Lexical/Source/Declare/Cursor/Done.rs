//! # Lexical::Declare::Cursor::Done: Done

impl<'a> super::DeclareCursor<'a> {

	/// Whether no non-trivia piece remains.
	pub fn Done(&mut self) -> bool { self.Peek().is_none() }
}
