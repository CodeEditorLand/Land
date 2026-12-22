//! # Composite::Catalogue: the 12 Divisions and their 4 Operations each
//!
//! ## Contract
//!
//! - `All` returns the 12 Divisions x 4 Operations in declaration order;
//!   `Division::Find` and the Operation lookups resolve by name; `Number` is
//!   the canonical address.
//!
//! ## Limits
//!
//! - Declaration data; it does not execute an Operation.

/// One Composite Division.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Division {

	Survey,

	Notation,

	Archive,

	Reason,

	Formation,

	Fabrication,

	Motion,

	Continuity,

	Exchange,

	Custody,

	Interaction,

	Evidence,
}

impl Division {

	/// Every Division in numbered order.
	pub fn All() -> [Division; 12] {
		[
			Division::Survey,

			Division::Notation,

			Division::Archive,

			Division::Reason,

			Division::Formation,

			Division::Fabrication,

			Division::Motion,

			Division::Continuity,

			Division::Exchange,

			Division::Custody,

			Division::Interaction,

			Division::Evidence,
		]
	}

	/// The two-digit division number.
	pub fn Number(self) -> &'static str {
		match self {
			Division::Survey => "01",

			Division::Notation => "02",

			Division::Archive => "03",

			Division::Reason => "04",

			Division::Formation => "05",

			Division::Fabrication => "06",

			Division::Motion => "07",

			Division::Continuity => "08",

			Division::Exchange => "09",

			Division::Custody => "10",

			Division::Interaction => "11",

			Division::Evidence => "12",
		}
	}

	/// The division's name.
	pub fn Name(self) -> &'static str {
		match self {
			Division::Survey => "Survey",

			Division::Notation => "Notation",

			Division::Archive => "Archive",

			Division::Reason => "Reason",

			Division::Formation => "Formation",

			Division::Fabrication => "Fabrication",

			Division::Motion => "Motion",

			Division::Continuity => "Continuity",

			Division::Exchange => "Exchange",

			Division::Custody => "Custody",

			Division::Interaction => "Interaction",

			Division::Evidence => "Evidence",
		}
	}

	/// The four Operations of this Division.
	pub fn Operations(self) -> [&'static str; 4] {
		match self {
			Division::Survey => ["Locate", "Inventory", "Watch", "Acquire"],

			Division::Notation => ["Encode", "Seal", "Resolve", "Convert"],

			Division::Archive => ["Store", "Index", "Project", "Recover"],

			Division::Reason => ["Parse", "Extract", "Query", "Infer"],

			Division::Formation => {
				["Bind", "Constrain", "Resolve", "Specialise"]
			},

			Division::Fabrication => ["Lower", "Emit", "Patch", "Compile"],

			Division::Motion => ["Enqueue", "Schedule", "Invoke", "Cancel"],

			Division::Continuity => {
				["Transition", "Replicate", "Merge", "Reconcile"]
			},

			Division::Exchange => ["Route", "Stream", "Batch", "Deliver"],

			Division::Custody => ["Grant", "Acquire", "Isolate", "Release"],

			Division::Interaction => ["Edit", "Render", "Input", "Present"],

			Division::Evidence => ["Measure", "Verify", "Explain", "Publish"],
		}
	}

	/// Every Operation in this Division as `Division/Operation`.
	pub fn Addresses(self) -> [String; 4] {
		let Operations = self.Operations();

		[
			format!("{}/{}", self.Name(), Operations[0]),

			format!("{}/{}", self.Name(), Operations[1]),

			format!("{}/{}", self.Name(), Operations[2]),

			format!("{}/{}", self.Name(), Operations[3]),
		]
	}

	/// Whether the Division owns the given Operation.
	pub fn Has_Operation(self, Operation:&str) -> bool {
		self.Operations().into_iter().any(|Each| Each == Operation)
	}

	/// Compile-time check that the Division owns the Operation literal.
	pub const fn Valid_Operation(self, Operation:&str) -> bool {
		const fn Same(Left:&[u8], Right:&[u8]) -> bool {
			if Left.len() != Right.len() {
				return false;
			}

			let mut Index = 0;

			while Index < Left.len() {
				if Left[Index] != Right[Index] {
					return false;
				}

				Index += 1;
			}

			true
		}

		let Op = Operation.as_bytes();

		match self {
			Division::Survey => {
				Same(Op, b"Locate")

					|| Same(Op, b"Inventory")

					|| Same(Op, b"Watch")

					|| Same(Op, b"Acquire")
			},

			Division::Notation => {
				Same(Op, b"Encode")

					|| Same(Op, b"Seal")

					|| Same(Op, b"Resolve")

					|| Same(Op, b"Convert")
			},

			Division::Archive => {
				Same(Op, b"Store")

					|| Same(Op, b"Index")

					|| Same(Op, b"Project")

					|| Same(Op, b"Recover")
			},

			Division::Reason => {
				Same(Op, b"Parse")

					|| Same(Op, b"Extract")

					|| Same(Op, b"Query")

					|| Same(Op, b"Infer")
			},

			Division::Formation => {
				Same(Op, b"Bind")

					|| Same(Op, b"Constrain")

					|| Same(Op, b"Resolve")

					|| Same(Op, b"Specialise")
			},

			Division::Fabrication => {
				Same(Op, b"Lower")

					|| Same(Op, b"Emit")

					|| Same(Op, b"Patch")

					|| Same(Op, b"Compile")
			},

			Division::Motion => {
				Same(Op, b"Enqueue")

					|| Same(Op, b"Schedule")

					|| Same(Op, b"Invoke")

					|| Same(Op, b"Cancel")
			},

			Division::Continuity => {
				Same(Op, b"Transition")

					|| Same(Op, b"Replicate")

					|| Same(Op, b"Merge")

					|| Same(Op, b"Reconcile")
			},

			Division::Exchange => {
				Same(Op, b"Route")

					|| Same(Op, b"Stream")

					|| Same(Op, b"Batch")

					|| Same(Op, b"Deliver")
			},

			Division::Custody => {
				Same(Op, b"Grant")

					|| Same(Op, b"Acquire")

					|| Same(Op, b"Isolate")

					|| Same(Op, b"Release")
			},

			Division::Interaction => {
				Same(Op, b"Edit")

					|| Same(Op, b"Render")

					|| Same(Op, b"Input")

					|| Same(Op, b"Present")
			},

			Division::Evidence => {
				Same(Op, b"Measure")

					|| Same(Op, b"Verify")

					|| Same(Op, b"Explain")

					|| Same(Op, b"Publish")
			},
		}
	}

	/// The Division with the given name.
	pub fn Find(Name:&str) -> Option<Division> {
		Division::All().into_iter().find(|Each| Each.Name() == Name)
	}

	/// The Division with the given two-digit number.
	pub fn From_Number(Number:&str) -> Option<Division> {
		Division::All().into_iter().find(|Each| Each.Number() == Number)
	}
}

/// All 48 operation addresses in Division order.
pub fn All_Addresses() -> Vec<String> {

	let mut Out = Vec::with_capacity(48);

	for Division in Division::All() {
		Out.extend(Division.Addresses());
	}

	Out
}

/// Whether a `Division/Operation` address exists.
pub fn Has(Address:&str) -> bool { Resolve(Address).is_some() }

/// Number of declared addresses.
pub fn Count() -> usize { All_Addresses().len() }

/// Resolve a `Division/Operation` address to its Division and Operation.
pub fn Resolve(Address:&str) -> Option<(Division, &'static str)> {

	let (Division_Name, Operation) = Address.split_once('/')?;

	let Division = Division::Find(Division_Name)?;

	Division
		.Operations()
		.into_iter()
		.find(|Each| *Each == Operation)
		.map(|Each| (Division, Each))
}

/// Build the address for a Division and one of its Operations.
pub fn Address(Division:Division, Operation:&str) -> Option<String> {

	if !Division.Has_Operation(Operation) {
		return None;
	}

	Some(format!("{}/{Operation}", Division.Name()))
}

/// Check the catalogue shape: twelve Divisions, four Operations each and
/// forty-eight unique addresses.
pub fn Validate() -> Result<(), String> {

	let Divisions = Division::All();

	if Divisions.len() != 12 {
		return Err(format!(
			"Composite catalogue has {} Divisions, expected 12",

			Divisions.len()
		));
	}

	let mut Seen = bbtree::unsync::BBTreeSet::new();

	for Division in Divisions {
		let Addresses = Division.Addresses();

		if Addresses.len() != 4 {
			return Err(format!(
				"Division `{}` has {} Operations, expected 4",

				Division.Name(),

				Addresses.len()
			));
		}

		for Address in Addresses {
			if !Seen.insert(Address.clone()) {
				return Err(format!(
					"Composite address `{Address}` is declared twice"
				));
			}
		}
	}

	Ok(())
}
