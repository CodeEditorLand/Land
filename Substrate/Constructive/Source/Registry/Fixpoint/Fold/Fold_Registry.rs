//! # Constructive::Registry::Fixpoint::Fold::Fold_Registry: verify and fold one registry

/// Fold a generated registry back into its rows: parse the text, read
/// `COUNT`, `DIGEST` and `ALL`, and verify that `COUNT` matches the row count
/// and `DIGEST` matches the `|`-joined cells. A mismatch is a failed
/// settlement.
pub fn Fn(
	Text:&str,
) -> Result<(usize, String, Vec<Vec<String>>), String> {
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
				if let syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Int(Value),
					..
				}) = *Item.expr
				{
					Count = Value.base10_parse().ok();
				}
			},

			"DIGEST" => {
				if let syn::Expr::Lit(syn::ExprLit {
					lit: syn::Lit::Str(Value),
					..
				}) = *Item.expr
				{
					Digest = Some(Value.value());
				}
			},

			"ALL" => {
				let Array = match *Item.expr {
					syn::Expr::Reference(Each) => *Each.expr,

					Each => Each,
				};

				if let syn::Expr::Array(Each) = Array {
					let mut Folded:Vec<Vec<String>> = Vec::new();

					for Elem in Each.elems {
						if let syn::Expr::Tuple(Cells) = Elem {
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
									}) => {
										Row.push(
											Value.base10_digits().to_string(),
										)
									},

									syn::Expr::Lit(syn::ExprLit {
										lit: syn::Lit::Bool(Value),
										..
									}) => Row.push(Value.value.to_string()),

									_ => {
										return Err("fold: ALL holds a cell \
										            that is neither a \
										            string nor an integer"
											.to_string());
									},
								}
							}

							Folded.push(Row);
						}
					}

					Rows = Some(Folded);
				}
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
