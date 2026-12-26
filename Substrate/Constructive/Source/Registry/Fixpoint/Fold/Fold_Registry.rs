//! # Constructive::Registry::Fixpoint::Fold::Fold_Registry: verify and fold one registry
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Result<(usize, String, Vec<Vec<String>>), String>`:
//!   parse the text, read `COUNT`, `DIGEST` and `ALL`, and verify that `COUNT`
//!   matches the row count and `DIGEST` matches the `|`-joined cells. A
//!   mismatch is a failed settlement.
//! - `MUST` refuse a malformed shape rather than fold around it: a `COUNT` that
//!   is not an unsigned integer literal, a `DIGEST` that is not a string
//!   literal, an `ALL` that is not an array literal, an `ALL` element that is
//!   not a tuple, a cell that is not a string, an integer or a bool literal,
//!   and a second declaration of `COUNT`, `DIGEST` or `ALL`.
//!
//! ## Limits
//!
//! - Folds literals only; a computed expression in `ALL` is a shape fault, not
//!   evaluated.

/// Fold a generated registry back into its rows: parse the text, read
/// `COUNT`, `DIGEST` and `ALL`, and verify that `COUNT` matches the row count
/// and `DIGEST` matches the `|`-joined cells. A mismatch is a failed
/// settlement.
pub fn Fn(Text:&str) -> Result<(usize, String, Vec<Vec<String>>), String> {
	let File = syn::parse_file(Text).map_err(|Each| {
		format!("fold: generated text does not parse: {Each}")
	})?;

	let mut Count:Option<usize> = None;

	let mut Digest:Option<String> = None;

	let mut Rows:Option<Vec<Vec<String>>> = None;

	for Item in File.items {
		let Item = match Item {
			syn::Item::Const(Each) => Each,

			_ => continue,
		};

		match Item.ident.to_string().as_str() {
			"COUNT" => {
				match Count.is_some() {
					true => return Err(
						"fold: generated text declares COUNT more than once"
							.to_string(),
					),

					false => {},
				}

				match *Item.expr {
					syn::Expr::Lit(syn::ExprLit {
						lit: syn::Lit::Int(Value),
						..
					}) => {
						Count = Some(Value.base10_parse::<usize>().map_err(
							|Each| {
								format!(
									"fold: COUNT is not a non-negative \
									 integer: {Each}"
								)
							},
						)?);
					},

					_ => {
						return Err(
							"fold: COUNT is not an integer literal".to_string()
						);
					},
				}
			},

			"DIGEST" => {
				match Digest.is_some() {
					true => {
						return Err(
							"fold: generated text declares DIGEST more than \
							 once"
								.to_string(),
						);
					},

					false => {},
				}

				match *Item.expr {
					syn::Expr::Lit(syn::ExprLit {
						lit: syn::Lit::Str(Value),
						..
					}) => Digest = Some(Value.value()),

					_ => {
						return Err(
							"fold: DIGEST is not a string literal".to_string()
						);
					},
				}
			},

			"ALL" => {
				match Rows.is_some() {
					true => {
						return Err(
							"fold: generated text declares ALL more than once"
								.to_string(),
						);
					},

					false => {},
				}

				let Array = match *Item.expr {
					syn::Expr::Reference(Each) => *Each.expr,

					Each => Each,
				};

				let syn::Expr::Array(Each) = Array else {
					return Err("fold: ALL is not an array literal".to_string());
				};

				let mut Folded:Vec<Vec<String>> = Vec::new();

				for Elem in Each.elems {
					let syn::Expr::Tuple(Cells) = Elem else {
						return Err(
							"fold: ALL holds an element that is not a tuple"
								.to_string(),
						);
					};

					let mut Row:Vec<String> = Vec::new();

					for Cell in Cells.elems {
						match Cell {
							syn::Expr::Lit(syn::ExprLit {
								lit: syn::Lit::Str(Value),
								..
							}) => Row.push(Value.value()),

							syn::Expr::Lit(syn::ExprLit {
								lit: syn::Lit::Int(Value),
								..
							}) => Row.push(Value.base10_digits().to_string()),

							syn::Expr::Lit(syn::ExprLit {
								lit: syn::Lit::Bool(Value),
								..
							}) => Row.push(Value.value.to_string()),

							_ => {
								return Err("fold: ALL holds a cell that is \
								            neither a string, an integer \
								            nor a bool"
									.to_string());
							},
						}
					}

					Folded.push(Row);
				}

				Rows = Some(Folded);
			},

			_ => {},
		}
	}

	let Rows = Rows.ok_or("fold: generated text has no ALL array")?;

	let Count = Count.ok_or("fold: generated text has no COUNT")?;

	let Digest = Digest.ok_or("fold: generated text has no DIGEST")?;

	let List =
		Rows.iter().map(|Cells| Cells.join("|")).collect::<Vec<_>>().join("\n");

	let Computed = Projective::File::Digest_Of::Fn(&List);

	if Count != Rows.len() {
		return Err(format!(
			"fold: COUNT {Count} does not match {} folded rows",
			Rows.len()
		));
	}

	if Digest != Computed {
		return Err(format!("fold: DIGEST {Digest} does not match {Computed}"));
	}

	Ok((Count, Digest, Rows))
}

#[cfg(test)]
mod Tests {
	/// A generated registry whose `DIGEST` is the digest of `List` and whose
	/// `ALL` array holds `Array` verbatim.
	fn Generated(Count:usize, List:&str, Array:&str) -> String {
		let Digest = Projective::File::Digest_Of::Fn(List);

		format!(
			"pub const DIGEST:&str = {Digest:?};\n\n\
			 pub const COUNT:usize = {Count};\n\n\
			 pub const ALL:&[(&str, &str)] = &[{Array}];\n"
		)
	}

	/// String, integer and bool cells fold to their literal text.
	#[test]
	fn Folds_String_Integer_And_Bool_Cells() {
		let Text = Generated(1, "a|1|true", r#"("a", 1usize, true)"#);

		let (Count, _Digest, Rows) = super::Fn(&Text).expect("folds");

		assert_eq!(Count, 1);

		assert_eq!(
			Rows,
			vec![vec![
				String::from("a"),
				String::from("1"),
				String::from("true")
			]]
		);
	}

	/// A non-tuple element in `ALL` is a shape fault, never silently skipped.
	#[test]
	fn Refuses_A_Non_Tuple_Element_In_All() {
		let Text = Generated(1, "a|b", r#"("a", "b"), 42"#);

		let Fault = super::Fn(&Text).expect_err("non-tuple element refused");

		assert!(Fault.contains("not a tuple"), "{Fault}");
	}

	/// A cell that is not a literal is a shape fault naming the cell kinds.
	#[test]
	fn Refuses_A_Non_Literal_Cell() {
		let Text = Generated(1, "a|b", r#"("a", compute())"#);

		let Fault = super::Fn(&Text).expect_err("computed cell refused");

		assert!(
			Fault.contains("neither a string, an integer nor a bool"),
			"{Fault}"
		);
	}

	/// A `COUNT` that is not an unsigned integer literal is refused by shape,
	/// not reported as a missing `COUNT`.
	#[test]
	fn Refuses_A_Mistyped_Count() {
		let Text = "pub const DIGEST:&str = \"x\";\n\
		            pub const COUNT:&str = \"1\";\n\
		            pub const ALL:&[(&str, &str)] = &[(\"a\", \"b\")];\n";

		let Fault = super::Fn(Text).expect_err("string COUNT refused");

		assert!(Fault.contains("COUNT is not an integer literal"), "{Fault}");
	}

	/// A `DIGEST` that is not a string literal is refused by shape.
	#[test]
	fn Refuses_A_Mistyped_Digest() {
		let Text = "pub const DIGEST:usize = 1;\n\
		            pub const COUNT:usize = 0;\n\
		            pub const ALL:&[(&str, &str)] = &[];\n";

		let Fault = super::Fn(Text).expect_err("integer DIGEST refused");

		assert!(Fault.contains("DIGEST is not a string literal"), "{Fault}");
	}

	/// An `ALL` that is not an array literal is refused by shape.
	#[test]
	fn Refuses_A_Non_Array_All() {
		let Text = "pub const DIGEST:&str = \"x\";\n\
		            pub const COUNT:usize = 0;\n\
		            pub const ALL:&[(&str, &str)] = OTHER;\n";

		let Fault = super::Fn(Text).expect_err("non-array ALL refused");

		assert!(Fault.contains("ALL is not an array literal"), "{Fault}");
	}

	/// A second declaration of `COUNT`, `DIGEST` or `ALL` is refused instead
	/// of silently letting the last one win.
	#[test]
	fn Refuses_Duplicate_Definitions() {
		let Base = Generated(0, "", "");

		for (Name, Extra) in [
			("COUNT", "pub const COUNT:usize = 0;\n"),
			("DIGEST", "pub const DIGEST:&str = \"x\";\n"),
			("ALL", "pub const ALL:&[(&str, &str)] = &[];\n"),
		] {
			let Fault = super::Fn(&format!("{Base}{Extra}"))
				.expect_err("duplicate declaration refused");

			assert!(
				Fault.contains(Name) && Fault.contains("more than once"),
				"{Name}: {Fault}"
			);
		}
	}
}
