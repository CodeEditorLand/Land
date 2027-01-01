//! # Lexical::Test::Carrier: canonical lexical Container row behavior

#[test]
fn Block_Row_Is_Canonical_Container() {
	let Declaration = Lexical::Declare::Block::Declaration::New::Fn(
		true,
		String::from("A"),
		Vec::new(),
		Lexical::Declare::Block::Body::BlockBodyEnumType::Template(Vec::new()),
	);

	let Block =
		Lexical::Declare::Block::New::Fn(false, None, vec![Declaration]);

	assert!(Block.Validate().is_ok());

	assert_eq!(Block.Body.Entry.len(), 1);

	assert_eq!(Block.Body.Entry[0].Body.Name, "A");

	assert_eq!(Block.Origin.Generator, "Lexical::Declare");

	assert_eq!(Lexical::Declare::Block::Entry_Count(&Block).Value(), 1);

	let Links = Lexical::Declare::Block::Entry_Links(&Block);

	assert_eq!(Links.len(), 1);

	assert_eq!(Links[0].Body.From, Block.NoticeID);

	assert_eq!(Links[0].Body.Target, Block.Body.Entry[0].NoticeID);
}

#[test]
fn Declaration_And_Table_Rows_Are_Canonical_Containers() {
	let Empty_Declaration = Lexical::Declare::Block::Declaration::New::Fn(
		false,
		String::from("Shape"),
		Vec::new(),
		Lexical::Declare::Block::Body::BlockBodyEnumType::Pipe(Vec::new()),
	);

	assert!(Empty_Declaration.Validate().is_ok());

	assert_eq!(Empty_Declaration.NoticeID, "shape/Shape");

	let Table = Lexical::Pipeline::Table::New::Fn(
		false,
		None,
		Vec::new(),
		vec![Lexical::Pipeline::Table::Shape::TableShapeRow {
			Composition: String::from("template"),
			ID: 1,
			Name: String::from("Shape"),
			Parameter: Vec::new(),
			Template: Vec::new(),
		}],
	);

	assert!(Table.Validate().is_ok());

	assert_eq!(Table.Body.Shape.len(), 1);

	assert_eq!(Table.Origin.Generator, "Lexical::Pipeline");

	assert_eq!(Table.NoticeID, "table/shared/lexeme");
}

#[test]
fn Row_Validation_Refuses_Empty_Domain_Identity() {
	assert!(
		Lexical::Declare::Block::BlockKind::Row_Of(
			String::from("block/local"),
			Lexical::Declare::Block::DeclareBlockBody {
				Entry: Vec::new(),
				Local: true,
				Name: Some(String::new()),
			},
		)
		.Validate()
		.is_err()
	);

	assert!(
		Lexical::Declare::Block::Declaration::DeclarationKind::Row_Of(
			String::from("atom/"),
			Lexical::Declare::Block::Declaration::Body {
				Body:
					Lexical::Declare::Block::Body::BlockBodyEnumType::Template(
						Vec::new(),
					),
				Is_Atom: true,
				Name: String::new(),
				Parameter: Vec::new(),
			},
		)
		.Validate()
		.is_err()
	);

	assert!(
		Lexical::Pipeline::Table::TableKind::Row_Of(
			String::from("table/shared/empty"),
			Lexical::Pipeline::Table::Body {
				Atom: Vec::new(),
				Local: false,
				Name: None,
				Shape: Vec::new(),
			},
		)
		.Validate()
		.is_err()
	);
}

use Carrier::ContainerRow;
