//! # Hosted::File::Port::Test: contract and adapter checks
//!
//! ## Contract
//!
//! - `Resolve_Error_Codes_In_Shared_Taxonomy`: every typed error code resolves through
//!   `Hosted::ErrorTaxonomy::Find`.
//! - `Virtual_Read_Write_Stat_Read_Directory_And_Glob`: the in-memory adapter
//!   round-trips files, implicit directories, atomic replace and segment globs.
//! - `Virtual_Rename_Copy_Delete_And_Canonical`: mutations move subtrees and
//!   report typed missing/already-exists errors.
//! - `Local_Round_Trip_Through_Shared_Atomic_Write_And_Canonical`: the local
//!   adapter reads, stats, lists, globs and atomically replaces under a scratch
//!   directory and leaves no sibling temporary behind.
//! - `Remote_Delegates_And_Preserves_Errors`: the transport-backed adapter
//!   forwards typed requests and keeps the transport's error.
//! - `Watch_Filters_Root_Recursion_And_Pattern`: the attached watch scope
//!   accepts only contained matching paths and drains in path order.
//! - `Async_Adapter_Reads_Virtual`: the blocking-pool facet preserves the typed
//!   contract.
//!
//! ## Limits
//!
//! - Local tests write only under a unique OS scratch directory and remove it;
//!   a panic leaves the scratch tree behind.

#[test]
fn Resolve_Error_Codes_In_Shared_Taxonomy() {

	let Errors = [
		Error::PortErrorEnum::Not_Found(PathBuf::from("missing")),

		Error::PortErrorEnum::Permission_Denied {
			Path:PathBuf::from("denied"),

			Reason:"denied".to_string(),
		},

		Error::PortErrorEnum::Already_Exists(PathBuf::from("exists")),

		Error::PortErrorEnum::Not_A_Directory(PathBuf::from("file")),

		Error::PortErrorEnum::Is_A_Directory(PathBuf::from("dir")),

		Error::PortErrorEnum::IO {
			Path:PathBuf::from("io"),

			Description:"io".to_string(),
		},

		Error::PortErrorEnum::Invalid_Path {
			Path:PathBuf::from("bad"),

			Reason:"bad".to_string(),
		},

		Error::PortErrorEnum::Not_Supported {
			Operation:Kind::PortKindEnum::Glob,

			Reason:"unsupported".to_string(),
		},

		Error::PortErrorEnum::Remote {
			Operation:Kind::PortKindEnum::Read,

			Description:"remote".to_string(),
		},

		Error::PortErrorEnum::Unexpected_Response {
			Operation:Kind::PortKindEnum::Stat,

			Expected:"metadata",
		},
	];

	for Each in Errors {
		assert!(
			crate::ErrorTaxonomy::Find(Each.Code()).is_some(),

			"missing taxonomy entry for {}",

			Each.Code()
		);
	}

	assert!(Error::PortErrorEnum::Not_Found(PathBuf::from("x")).Path().is_some());

	assert!(
		Error::PortErrorEnum::Not_Supported {
			Operation:Kind::PortKindEnum::Glob,
			Reason:"unsupported".to_string(),
		}
		.Path()
		.is_none()
	);

	assert_eq!(
		Error::PortErrorEnum::From_IO(
			&std::io::Error::new(std::io::ErrorKind::NotFound, "gone"),

			Path::new("x"),

			Kind::PortKindEnum::Read,
		),

		Error::PortErrorEnum::Not_Found(PathBuf::from("x"))
	);
}

#[test]
fn Virtual_Read_Write_Stat_Read_Directory_And_Glob() {

	let Virtual = Virtual::PortVirtual::New();

	Virtual.Write(Path::new("a/one.txt"), b"one").expect("write one");

	Virtual.Write(Path::new("a/b/two.txt"), b"two").expect("write two");

	assert_eq!(
		Virtual.Read(Path::new("a/one.txt")).expect("read one"),

		b"one".to_vec()
	);

	assert_eq!(
		Virtual.Read(Path::new("missing")).expect_err("missing read"),

		Error::PortErrorEnum::Not_Found(PathBuf::from("missing"))
	);

	let Metadata = Virtual.Stat(Path::new("a/one.txt")).expect("stat file");

	assert_eq!(Metadata.Kind, Entry_Kind::PortEntry_Kind::File);

	assert_eq!(Metadata.Size, 3);

	let Directory = Virtual.Stat(Path::new("a")).expect("stat directory");

	assert_eq!(Directory.Kind, Entry_Kind::PortEntry_Kind::Directory);

	let Entries = Virtual.Read_Directory(Path::new("a")).expect("readdir a");

	assert_eq!(
		Entries.iter().map(|Each| Each.Name.as_str()).collect::<Vec<_>>(),

		vec!["b", "one.txt"]
	);

	assert_eq!(Entries[0].Kind, Entry_Kind::PortEntry_Kind::Directory);

	assert_eq!(Entries[1].Kind, Entry_Kind::PortEntry_Kind::File);

	Virtual
		.Atomic_Replace(Path::new("a/one.txt"), b"changed")
		.expect("atomic replace");

	assert_eq!(
		Virtual.Read(Path::new("a/one.txt")).expect("read replaced"),

		b"changed".to_vec()
	);

	let Matches =
		Virtual.Glob(Path::new("a"), "**/*.txt").expect("glob text files");

	assert_eq!(
		Matches,

		vec![PathBuf::from("a/b/two.txt"), PathBuf::from("a/one.txt"),]
	);

	let Every = Virtual.Glob(Path::new("a"), "**").expect("glob every");

	assert_eq!(Every.len(), 2);

	assert_eq!(
		Virtual.Read(Path::new("a")).expect_err("read directory as file"),

		Error::PortErrorEnum::Is_A_Directory(PathBuf::from("a"))
	);

	assert_eq!(
		Virtual.Read(Path::new("../escape")).expect_err("parent traversal"),

		Error::PortErrorEnum::Invalid_Path {
			Path:PathBuf::from("../escape"),
			Reason:"parent traversal is not allowed in the virtual adapter"
				.to_string(),
		}
	);
}

#[test]
fn Virtual_Rename_Copy_Delete_And_Canonical() {

	let Virtual = Virtual::PortVirtual::New();

	Virtual.Write(Path::new("tree/a.txt"), b"a").expect("write a");

	Virtual.Write(Path::new("tree/sub/b.txt"), b"b").expect("write b");

	Virtual
		.Copy(Path::new("tree"), Path::new("copy"), true)
		.expect("copy tree");

	assert_eq!(
		Virtual.Read(Path::new("copy/sub/b.txt")).expect("read copied"),

		b"b".to_vec()
	);

	Virtual
		.Rename(Path::new("copy"), Path::new("moved"), true)
		.expect("rename tree");

	assert!(Virtual.Exists(Path::new("copy")).expect("copy gone") == false);

	assert!(
		Virtual
			.Exists(Path::new("moved/sub/b.txt"))
			.expect("moved file exists")
	);

	assert_eq!(
		Virtual
			.Rename(Path::new("tree"), Path::new("moved"), false)
			.expect_err("rename over existing"),

		Error::PortErrorEnum::Already_Exists(PathBuf::from("moved"))
	);

	Virtual.Delete(Path::new("moved"), true).expect("delete tree");

	assert!(
		Virtual
			.Exists(Path::new("moved/sub/b.txt"))
			.expect("deleted file gone")
			== false
	);

	assert_eq!(
		Virtual
			.Delete(Path::new("missing"), false)
			.expect_err("delete missing"),

		Error::PortErrorEnum::Not_Found(PathBuf::from("missing"))
	);

	assert_eq!(
		Virtual.Canonical(Path::new("tree/./a.txt")).expect("canonical"),

		PathBuf::from("tree/a.txt")
	);

	Virtual
		.Create_Directory(Path::new("empty"), false)
		.expect("create directory");

	assert!(
		Virtual
			.Read_Directory(Path::new("empty"))
			.expect("read empty")
			.is_empty()
	);
}

#[test]
fn Local_Round_Trip_Through_Shared_Atomic_Write_And_Canonical() {

	let Root = TestSupport::Scratch::Dir::Fn("hosted-file-port", "local");

	let Local = Local::PortLocal::New();

	let One = Root.join("nested").join("one.txt");

	let Two = Root.join("nested").join("two.txt");

	Local.Atomic_Replace(&One, b"one").expect("atomic replace one");

	Local.Write(&Two, b"two").expect("write two");

	assert_eq!(Local.Read(&One).expect("read one"), b"one".to_vec());

	let Metadata = Local.Stat(&One).expect("stat one");

	assert_eq!(Metadata.Kind, Entry_Kind::PortEntry_Kind::File);

	assert_eq!(Metadata.Size, 3);

	let Link = Local.Link_Stat(&One).expect("link stat one");

	assert_eq!(Link.Kind, Entry_Kind::PortEntry_Kind::File);

	assert!(!Link.Symlink);

	let Entries = Local.Read_Directory(&Root.join("nested")).expect("readdir");

	assert_eq!(
		Entries.iter().map(|Each| Each.Name.as_str()).collect::<Vec<_>>(),

		vec!["one.txt", "two.txt"]
	);

	let Matches = Local.Glob(&Root, "**/*.txt").expect("glob text files");

	assert_eq!(Matches.len(), 2);

	let Canonical = Local.Canonical(&One).expect("canonical one");

	assert!(Canonical.is_absolute());

	Local.Atomic_Replace(&One, b"replaced").expect("atomic replace again");

	assert_eq!(Local.Read(&One).expect("read replaced"), b"replaced".to_vec());

	let Copied = Root.join("nested").join("copy.txt");

	Local.Copy(&One, &Copied, false).expect("copy one");

	assert_eq!(Local.Read(&Copied).expect("read copy"), b"replaced".to_vec());

	let Renamed = Root.join("nested").join("renamed.txt");

	Local.Rename(&Copied, &Renamed, false).expect("rename copy");

	assert!(Local.Exists(&Renamed).expect("renamed exists"));

	assert!(!Local.Exists(&Copied).expect("copy gone"));

	Local.Delete(&Renamed, false).expect("delete renamed");

	assert!(!Local.Exists(&Renamed).expect("deleted gone"));

	let Siblings:Vec<PathBuf> = std::fs::read_dir(&Root.join("nested"))
		.expect("list siblings")
		.filter_map(Result::ok)
		.map(|Each| Each.path())
		.filter(|Each| {
			Each.file_name()
				.map(|Name| Name.to_string_lossy().ends_with(".tmp"))
				.unwrap_or(false)
		})
		.collect();

	assert!(Siblings.is_empty(), "leftover temporary: {Siblings:?}");

	TestSupport::Scratch::Clean::Fn(&Root);
}

#[test]
fn Remote_Delegates_And_Preserves_Errors() {

	let Remote = Remote::PortRemoteRow::From_Function(|Operation| {
		match Operation {
			Request::PortRequestEnum::Read(Path) => {
				Ok(Response::PortResponseEnum::Bytes(
					Path.to_string_lossy().into_owned().into_bytes(),
				))
			},

			Request::PortRequestEnum::Stat(Path) => {
				Err(Error::PortErrorEnum::Remote {
					Operation:Kind::PortKindEnum::Stat,
					Description:format!("missing {}", Path.display()),
				})
			},

			Other => {
				Err(Error::PortErrorEnum::Not_Supported {
					Operation:Other.Kind(),
					Reason:"test transport".to_string(),
				})
			},
		}
	});

	assert_eq!(
		Remote.Read(Path::new("remote.txt")).expect("remote read"),

		b"remote.txt".to_vec()
	);

	assert_eq!(
		Remote.Stat(Path::new("gone")).expect_err("remote stat"),

		Error::PortErrorEnum::Remote {
			Operation:Kind::PortKindEnum::Stat,
			Description:"missing gone".to_string(),
		}
	);

	assert!(matches!(
		Remote.Exists(Path::new("x")),

		Err(Error::PortErrorEnum::Not_Supported { .. })
	));
}

#[test]
fn Watch_Filters_Root_Recursion_And_Pattern() {

	let Now = Instant::now();

	let mut Watch = Watch::PortWatch::New(
		PathBuf::from("root"),

		false,

		Some("**/*.txt".to_string()),

		Options::New(Duration::from_millis(10), 16),
	);

	assert!(
		Watch.Accepts(Path::new("root/a.txt")),

		"direct text file accepted"
	);

	assert!(
		!Watch.Accepts(Path::new("root/sub/a.txt")),

		"non-recursive rejects nested"
	);

	assert!(
		!Watch.Accepts(Path::new("elsewhere/a.txt")),

		"outside root rejected"
	);

	assert!(
		!Watch.Accepts(Path::new("root/a.rs")),

		"pattern mismatch rejected"
	);

	assert_eq!(
		Watch.Notify(Path::new("root/b.txt"), crate::Watch::Kind::Modify, Now),

		crate::Watch::Submit_Outcome::Accepted
	);

	assert_eq!(
		Watch.Notify(Path::new("root/a.txt"), crate::Watch::Kind::Create, Now),

		crate::Watch::Submit_Outcome::Accepted
	);

	assert_eq!(
		Watch.Notify(
			Path::new("elsewhere/a.txt"),

			crate::Watch::Kind::Create,

			Now
		),

		crate::Watch::Submit_Outcome::Ignored
	);

	let Events = Watch.Flush(Now + Duration::from_millis(20));

	assert_eq!(
		Events.iter().map(|Each| Each.Path.clone()).collect::<Vec<_>>(),

		vec![PathBuf::from("root/a.txt"), PathBuf::from("root/b.txt")]
	);

	assert_eq!(Watch.Pending(), 0);
}

#[cfg(not(target_family = "wasm"))]
#[test]
fn Async_Adapter_Reads_Virtual() {

	use super::{Async, Async::PortAsync as Async_Trait};

	let Runtime = tokio::runtime::Builder::new_current_thread()
		.enable_all()
		.build()
		.expect("runtime");

	Runtime.block_on(async {
		let Provider = Async::Adapter::New(Virtual::PortVirtual::New());

		Provider
			.Write(Path::new("async/one.txt"), b"async")
			.await
			.expect("async write");

		assert_eq!(
			Provider
				.Read(Path::new("async/one.txt"))
				.await
				.expect("async read"),

			b"async".to_vec()
		);

		assert!(
			Provider.Exists(Path::new("async")).await.expect("async exists")
		);
	});
}

use std::{
	path::{Path, PathBuf},
	time::{Duration, Instant},
};

use super::{
	Entry_Kind,
	Error,
	Kind,
	Local,
	Provider,
	Provider::PortProvider as Provider_Trait,
	Remote,
	Request,
	Response,
	Virtual,
	Watch,
};

use crate::Debounce::Options;

/// Contract law rows: closed Carrier families and absence law for the port.
#[test]
fn Emit_Held_Law_Rows_For_Closed_Families() {

	assert!(Carrier::Assert_Contract_Coverage().Validate().is_ok());
}

