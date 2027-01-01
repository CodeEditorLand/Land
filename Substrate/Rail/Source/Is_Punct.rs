//! # Rail::Is_Punct: whether a token is a given punctuation character
//!
//! ## Contract
//!
//! - `Fn(&TokenTree, <Character>) -> bool` MUST report whether a token is the
//!   given punctuation character.
//!
//! ## Limits
//!
//! - Punctuation tokens only.

/// Whether a token is the given punctuation character.
pub(crate) fn Fn(Token: &TokenTree, Character: char) -> bool {

	matches!(Token, TokenTree::Punct(Punctuation) if Punctuation.as_char() == Character)
}

use proc_macro2::TokenTree;
