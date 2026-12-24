//! # Lexical::Declare::Cursor::Done: Done

impl super::Struct {
	/// Whether no non-trivia piece remains.
	pub fn Done(&mut self) -> bool { self.Peek().is_none() }
}
