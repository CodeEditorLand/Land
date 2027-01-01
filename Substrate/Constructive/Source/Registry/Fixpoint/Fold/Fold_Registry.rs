//! # Constructive::Registry::Fixpoint::Fold::Fold_Registry: verify and fold one registry
//!
//! ## Contract
//!
//! - `Fn(Text:&str) -> Result<(usize, String, Vec<Vec<String>>), String>`:
//!   parse the text, read `COUNT`, `DIGEST` and `ALL`, and verify that `COUNT`
//!   matches the row count and `DIGEST` matches the `|`-joined cells. A
//!   mismatch is a failed settlement.
//! - A store-backed compact table declares `STORED = true` with an empty `ALL`:
//!   its `COUNT` and `DIGEST` are the semantic values over rows that live in
//!   `Knowledge.redb`, so they are returned without an `ALL` row comparison; a
//!   stored table that carries rows is refused.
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
pub fn Fn(Text: &str) -> Result<(usize, String, Vec<Vec<String>>), String> {
	let File = syn::parse_file(Text).map_err(|Each| {
		format!("fold: generated text does not parse: {Each}")
	})?;

	let mut Count: Option<usize> = None;

	let mut Digest: Option<String> = None;

	let mut Rows: Option<Vec<Vec<String>>> = None;

	let mut Stored: Option<bool> = None;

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

				let mut Folded: Vec<Vec<String>> = Vec::new();

				for Elem in Each.elems {
					let syn::Expr::Tuple(Cells) = Elem else {
						return Err(
							"fold: ALL holds an element that is not a tuple"
								.to_string(),
						);
					};

					let mut Row: Vec<String> = Vec::new();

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

			"STORED" => {
				match Stored.is_some() {
					true => return Err(
						"fold: generated text declares STORED more than once"
							.to_string(),
					),

					false => {},
				}

				match *Item.expr {
					syn::Expr::Lit(syn::ExprLit {
						lit: syn::Lit::Bool(Value),
						..
					}) => Stored = Some(Value.value),

					_ => {
						return Err(
							"fold: STORED is not a bool literal".to_string()
						);
					},
				}
			},

			_ => {},
		}
	}

	let Stored = Stored.unwrap_or(false);

	if Stored {
		let Rows = Rows.unwrap_or_default();

		if !Rows.is_empty() {
			return Err(
				"fold: a STORED table must not carry compiled rows".to_string()
			);
		}

		let Count = Count.ok_or("fold: generated text has no COUNT")?;

		let Digest = Digest.ok_or("fold: generated text has no DIGEST")?;

		return Ok((Count, Digest, Rows));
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
	fn Generated(Count: usize, List: &str, Array: &str) -> String {
		let Digest = Projective::File::Digest_Of::Fn(List);

		format!(
			"pub const DIGEST:&str = {Digest:?};\n\n\
			 pub const COUNT:usize = {Count};\n\n\
			 pub const ALL:&[(&str, &str)] = &[{Array}];\n"
		)
	}

	/// String, integer and bool cells fold to their literal text, and the
	/// folded count and digest agree with the rows they measure.
	#[test]
	fn Fold_Cells_And_Verify_Count_And_Digest_Against_Folded_Rows() {
		let Text = Generated(1, "a|1|true", r#"("a", 1usize, true)"#);

		let (Count, Digest, Rows) = super::Fn(&Text).expect("folds");

		assert_eq!(Count, Rows.len());

		assert_eq!(
			Rows,
			vec![vec![
				String::from("a"),
				String::from("1"),
				String::from("true")
			]]
		);

		let List = Rows
			.iter()
			.map(|Cells| Cells.join("|"))
			.collect::<Vec<_>>()
			.join("\n");

		assert_eq!(Digest, Projective::File::Digest_Of::Fn(&List));
	}

	/// A count or digest that disagrees with the folded rows is a failed
	/// settlement, never a silently accepted measurement.
	#[test]
	fn Refuse_Mismatched_Count_Or_Digest() {
		let Wrong_Count = Generated(2, "a|1|true", r#"("a", 1usize, true)"#);

		assert!(
			super::Fn(&Wrong_Count)
				.expect_err("count mismatch refused")
				.contains("COUNT")
		);

		let Wrong_Digest = Generated(1, "a|1|true", r#"("a", 1usize, true)"#)
			.replace("DIGEST:&str = \"", "DIGEST:&str = \"tampered");

		assert!(
			super::Fn(&Wrong_Digest)
				.expect_err("digest mismatch refused")
				.contains("DIGEST")
		);
	}

	/// Malformed registry shapes are refused by name: non-tuple element,
	/// computed cell, mistyped COUNT/DIGEST and non-array ALL.
	#[test]
	fn Refuse_Malformed_Registry_Shapes() {
		let Cases:[(String, &str); 5] = [
			(Generated(1, "a|b", r#"("a", "b"), 42"#), "not a tuple"),

			(Generated(1, "a|b", r#"("a", compute())"#), "neither a string, an integer nor a bool"),

			("pub const DIGEST:&str = \"x\";\npub const COUNT:&str = \"1\";\npub const ALL:&[(&str, &str)] = &[(\"a\", \"b\")];\n".to_string(), "COUNT is not an integer literal"),

			("pub const DIGEST:usize = 1;\npub const COUNT:usize = 0;\npub const ALL:&[(&str, &str)] = &[];\n".to_string(), "DIGEST is not a string literal"),

			("pub const DIGEST:&str = \"x\";\npub const COUNT:usize = 0;\npub const ALL:&[(&str, &str)] = OTHER;\n".to_string(), "ALL is not an array literal"),
		];

		for (Text, Expected) in Cases {
			let Fault = super::Fn(&Text).expect_err("malformed shape refused");

			assert!(Fault.contains(Expected), "{Expected}: {Fault}");
		}
	}

	/// A second declaration of COUNT, DIGEST or ALL is refused: one owner per
	/// registry field.
	#[test]
	fn Refuse_Duplicate_Definitions_One_Owner() {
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

	/// A store-backed compact table returns its semantic count and digest
	/// unchanged with no compiled rows, and refuses compiled rows.
	#[test]
	fn Fold_Stored_Table_Without_Rows_And_Refuse_Compiled_Rows() {
		let Digest = "semantic-digest";

		let Text = format!(
			"pub const DIGEST:&str = \"{Digest}\";\npub const COUNT:usize = 3usize;\npub const STORED:bool = true;\npub const ALL:&[(&str, &str)] = &[];\n"
		);

		let (Count, Folded, Rows) =
			super::Fn(&Text).expect("stored table folds");

		assert_eq!(Count, 3);

		assert_eq!(Folded, Digest);

		assert!(Rows.is_empty());

		let Carrying = "pub const DIGEST:&str = \"x\";\npub const COUNT:usize = 1usize;\npub const STORED:bool = true;\npub const ALL:&[(&str, &str)] = &[(\"a\", \"b\")];\n";

		let Fault = super::Fn(Carrying).expect_err("stored rows refused");

		assert!(Fault.contains("must not carry compiled rows"), "{Fault}");
	}
}
