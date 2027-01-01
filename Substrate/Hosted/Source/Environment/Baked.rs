//! # Hosted::Environment::Baked: the one resolver for build-baked environment snapshots
//!
//! ## Contract
//!
//! - `Snapshot`: the immutable build-baked row table (`&'static [(&'static str,
//!   &'static str)]`) emitted by the consuming crate's build script (for
//!   example `Compositional::Environment::Prewarm` into `OUT_DIR`). It owns
//!   `Get(<Key>)`, `Rows()`, `Tiers()`, `Resolve(<Key>)` and `Expand(<Value>)`.
//! - `Resolve(<Key>)` reads the process environment first through
//!   `Environment::Read::String`, then the baked row, and expands every
//!   `${Key}` / `$Key` reference recursively (env first at each level,
//!   depth-guarded at 16 so a cycle yields the reference unexpanded).
//! - `Tiers()` iterates the baked rows whose key starts with `Tier`.
//! - `MUST` be the only resolver for baked build-profile rows; consumers bind
//!   their generated snapshot rows and call `Snapshot::Resolve` instead of
//!   defining a local `Get`/`Resolve`/`Expand`/`Tiers` copy.
//!
//! ## Limits
//!
//! - The snapshot is immutable for the process lifetime; a changed build
//!   profile requires a rebuild (or a runtime override read through `Read`).
//! - `Expand` leaves unknown `$Key` / `${Key}` references unexpanded.

/// One immutable build-baked environment snapshot.
#[derive(Clone, Copy, Debug)]
pub struct Snapshot {
	/// Sorted `(Key, Value)` rows baked by the consuming crate's build script.
	Rows: &'static [(&'static str, &'static str)],
}

impl Snapshot {
	/// Bind a generated row table as the baked snapshot.
	pub const fn New(Rows: &'static [(&'static str, &'static str)]) -> Self {
		Self { Rows }
	}

	/// The baked rows, in generated order.
	pub const fn Rows(&self) -> &'static [(&'static str, &'static str)] {
		self.Rows
	}

	/// The baked value for `Key`, or `None` when the build did not bake it.
	pub fn Get(&self, Key: &str) -> Option<&'static str> {
		self.Rows.iter().find(|(Each, _)| *Each == Key).map(|(_, Value)| *Value)
	}

	/// Resolve a key: the process environment first, then the baked row, then
	/// every `${Key}` / `$Key` reference in the value recursively (multi-pass,
	/// env first at each level, depth-guarded at 16 so a cycle yields the
	/// reference unexpanded instead of looping).
	pub fn Resolve(&self, Key: &str) -> Option<String> {
		self.Resolve_Depth(Key, 0)
	}

	fn Resolve_Depth(&self, Key: &str, Depth: u8) -> Option<String> {
		if Depth > 16 {
			return None;
		}

		let Value = super::Read::String(Key)
			.or_else(|| self.Get(Key).map(|Each| Each.to_string()))?;

		Some(self.Expand_Depth(&Value, Depth))
	}

	/// Expand every `${Key}` / `$Key` reference in `Value` against this
	/// snapshot.
	pub fn Expand(&self, Value: &str) -> String { self.Expand_Depth(Value, 0) }

	fn Expand_Depth(&self, Value: &str, Depth: u8) -> String {
		let mut Out = crate::Text::Builder::TextBuilderRow::New();

		let mut Rest = Value;

		while let Some(At) = Rest.find('$') {
			Out.Text(&Rest[..At]);

			let After = &Rest[At + 1..];

			let (Name, Next) = match After.strip_prefix('{') {
				Some(Body) => {
					match Body.find('}') {
						Some(End) => {
							(Body[..End].to_string(), &Body[End + 1..])
						},

						None => (String::new(), After),
					}
				},

				None => {
					let Len = After
						.bytes()
						.take_while(|Each| {
							Each.is_ascii_alphanumeric() || *Each == b'_'
						})
						.count();

					(After[..Len].to_string(), &After[Len..])
				},
			};

			if Name.is_empty() {
				Out.Char('$');

				Rest = After;

				continue;
			}

			match self.Resolve_Depth(&Name, Depth + 1) {
				Some(Resolved) => {
					Out.Text(&Resolved);
				},

				None => {
					Out.Char('$');

					Out.Text(&Name);
				},
			}

			Rest = Next;
		}

		Out.Text(Rest);

		Out.Finish()
	}

	/// The baked rows whose key starts with `Tier`.
	pub fn Tiers(&self) -> impl Iterator<Item = (&'static str, &'static str)> {
		self.Rows.iter().copied().filter(|(Key, _)| Key.starts_with("Tier"))
	}
}
