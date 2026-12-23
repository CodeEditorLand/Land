//! # LibraryStore::Generation::Artifact: the generic artifact generation machine
//!
//! ## Contract
//!
//! - `Kind`: one artifact kind supplies `Plan(Input) -> Plan`, `Model(Plan) ->
//!   Model` (the typed model text or inventory), `Render(Plan, Model, Current)
//!   -> Text`, `Verify(Plan, Text) -> ()`, `Target(Plan) -> Path` and
//!   `Producer() -> &str`.
//! - `Machine<K>`: the explicit generation lifecycle `Discovered -> Planned ->
//!   Derived -> Rendered -> Validated -> Compared -> Written | Unchanged ->
//!   Verified`, with `Failed` from every working state.
//! - `Plan`, `Model`, `Render`, `Verify` and `Commit`: each advances the
//!   authored `Generation` rows through `Machine::Advance::Fn` and delegates
//!   the artifact work to `Kind`; a transition out of order is refused by the
//!   machine row lookup.
//! - `Commit(DryRun) -> Effect::Enum`: returns `Write { Path, Bytes, Producer
//!   }` for a changed non-dry run, and `Record { Receipt, Produced_By }` for an
//!   unchanged or dry run; it MUST NOT write (mechanism: pure return value).
//! - `MUST` keep the artifact kind generic over its input and plan types and
//!   delegate rendering to `Kind` (`tsrs`, Rust or JSON renderers) (mechanism:
//!   associated types and `Kind::Render`).
//! - Refuses an effect with an empty path or producer through
//!   `Effect::Enum::Validate` (mechanism: `Result`).
//!
//! ## Limits
//!
//! - Does not interpret the returned effect; `Effect::Apply::Fn` owns the
//!   interpretation and the receipt store, and the caller's stage owns
//!   `Hosted::File` and `Eliminate::Emit`.
//! - Does not choose the artifact kind's provenance banner; `Producer` travels
//!   with the `Write` effect.
//! - Does not compare byte-for-byte on a dry run; `Changed` is the comparison
//!   result and `Unchanged` is the no-write state.
//!
//! Because: Plan, Model, Render, Verify, Diff and Commit are one explicit
//! machine over authored rows, so a new artifact kind is a `Kind`
//! implementation and never a second write decision.

use super::Effect;

/// One artifact kind the generic machine drives.
pub trait Kind {
	/// The typed generator input (facts, ledgers, assembly records).
	type Input;

	/// The planned artifact identity and paths.
	type Plan;

	/// Build the plan from the typed input.
	///
	/// # Errors
	///
	/// Returns the generator's refusal.
	fn Plan(&self, Input:&Self::Input) -> Result<Self::Plan, String>;

	/// Derive the typed model from the plan.
	///
	/// # Errors
	///
	/// Returns the generator's refusal.
	fn Model(&self, Plan:&Self::Plan) -> Result<String, String>;

	/// Render the artifact text from the model and the current text.
	///
	/// # Errors
	///
	/// Returns the renderer's refusal.
	fn Render(
		&self,

		Plan:&Self::Plan,

		Model:&str,

		Current:&str,
	) -> Result<String, String>;

	/// Verify the rendered text parses and passes the artifact checks.
	///
	/// # Errors
	///
	/// Returns the verifier's refusal.
	fn Verify(&self, Plan:&Self::Plan, Text:&str) -> Result<(), String>;

	/// The output path relative to the Land root.
	fn Target(&self, Plan:&Self::Plan) -> String;

	/// The provenance producer stamped on the output.
	fn Producer(&self) -> &'static str;
}

/// One generic artifact generation run.
pub struct Machine<K:Kind> {
	/// The current authored lifecycle state.
	pub State:String,

	/// The artifact kind.
	pub Kind:K,

	/// The planned artifact, after `Plan`.
	pub Plan:Option<K::Plan>,

	/// The derived model, after `Model`.
	pub Model:Option<String>,

	/// The text currently on disk (or the empty string for a new file).
	pub Current:String,

	/// The rendered text, after `Render`.
	pub Rendered:String,

	/// Whether `Rendered` differs from `Current`.
	pub Changed:bool,

	/// The authored `Generation` machine rows.
	pub Rows:Vec<crate::Machine::Type>,
}

impl<K:Kind> Machine<K> {
	/// Create a machine in `Discovered`.
	pub fn New(Kind:K, Current:&str) -> Self {
		Self {
			State:String::from("Discovered"),

			Kind,

			Plan:None,

			Model:None,

			Current:Current.to_string(),

			Rendered:String::new(),

			Changed:false,

			Rows:crate::Machine::Defaults(),
		}
	}

	/// Build the plan and enter `Planned`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or generator refusal.
	pub fn Plan(&mut self, Input:&K::Input) -> Result<(), String> {
		let Next = self.Advance("Plan")?;

		let Plan = self.Kind.Plan(Input)?;

		self.Plan = Some(Plan);

		self.State = Next;

		Ok(())
	}

	/// Derive the model and enter `Derived`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or generator refusal.
	pub fn Model(&mut self) -> Result<(), String> {
		let Next = self.Advance("Model")?;

		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		let Model = self.Kind.Model(Plan)?;

		self.Model = Some(Model);

		self.State = Next;

		Ok(())
	}

	/// Render the text and enter `Rendered`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or renderer refusal.
	pub fn Render(&mut self) -> Result<(), String> {
		let Next = self.Advance("Render")?;

		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		let Model = self
			.Model
			.as_ref()
			.ok_or_else(|| String::from("generation has no model"))?;

		let Rendered = self.Kind.Render(Plan, Model, &self.Current)?;

		self.Rendered = Rendered;

		self.State = Next;

		Ok(())
	}

	/// Validate the rendered text, compare it with the current text and enter
	/// `Compared`.
	///
	/// # Errors
	///
	/// Returns a lifecycle, verifier or comparison refusal.
	pub fn Verify(&mut self) -> Result<(), String> {
		let Next = self.Advance("Validate")?;

		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		self.Kind.Verify(Plan, &self.Rendered)?;

		let Compare = self.Advance_From(&Next, "Compare")?;

		self.Changed = self.Rendered != self.Current;

		self.State = Compare;

		Ok(())
	}

	/// Return the commit effect intent and enter `Written` or `Unchanged`.
	///
	/// # Errors
	///
	/// Returns a lifecycle refusal or an invalid effect refusal.
	pub fn Commit(&mut self, DryRun:bool) -> Result<Effect::Enum, String> {
		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		let Write = self.Changed && !DryRun;

		let Next = self.Advance(match Write {
			true => "Write",

			false => "Skip",
		})?;

		let Intent = match Write {
			true => {
				Effect::Enum::Write {
					Path:self.Kind.Target(Plan),

					Bytes:self.Rendered.clone().into_bytes(),

					Producer:self.Kind.Producer().to_string(),
				}
			},

			false => {
				Effect::Enum::Record {
					Receipt:format!(
						"{}:{}",
						self.Kind.Target(Plan),
						match self.Changed {
							true => "dry-run",

							false => "unchanged",
						}
					),

					Produced_By:self.Kind.Producer().to_string(),
				}
			},
		};

		Intent.Validate()?;

		self.State = Next;

		Ok(Intent)
	}

	/// Verify after a commit and enter `Verified`.
	///
	/// # Errors
	///
	/// Returns a lifecycle or verifier refusal.
	pub fn Verify_Write(&mut self) -> Result<(), String> {
		let Plan = self
			.Plan
			.as_ref()
			.ok_or_else(|| String::from("generation has no plan"))?;

		self.Kind.Verify(Plan, &self.Rendered)?;

		let Next = self.Advance("Verify")?;

		self.State = Next;

		Ok(())
	}

	/// Advance from the current state by one event.
	fn Advance(&self, Event:&str) -> Result<String, String> {
		self.Advance_From(&self.State, Event)
	}

	/// Advance from an explicit state by one event.
	fn Advance_From(&self, From:&str, Event:&str) -> Result<String, String> {
		crate::Machine::Advance::Fn(&self.Rows, "Generation", From, Event)
	}
}
