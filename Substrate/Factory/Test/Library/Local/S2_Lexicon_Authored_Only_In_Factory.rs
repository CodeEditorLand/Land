//! # Factory::Test::Library::Local::S2_Lexicon_Authored_Only_In_Factory: S2 fixture
//!
//! ## Contract
//!
//! - The S2 domain lexicon is authored only as a local fixture in these tests
//!   and its shapes expand to the `::s2rst::s2` calls.

#[test]
fn Fn() {

	let Local = Factory::Local::Compile::Fn(r#"
use Lexeme::L;

L! {
	local V

	atom LatLng(Lat, Lng) = quote {
		::s2rst::s2::LatLng::from_degrees(#Lat, #Lng).to_point()
	};
	atom Normalize = quote { ::s2rst::s2::Point::normalize(#Input) };
	atom Genic = quote { #Input.to_string() };
	atom Cell(Token) = quote {
		::s2rst::s2::Cell::from_cell_id(::s2rst::s2::CellId::from_token(#Token))
	};
	atom Face = quote { #Input.face() };
	atom Level = quote { #Input.level() };
	atom Parent = quote { #Input.parent() };
	atom Child(Index) = quote { #Input.children()[#Index] };
	atom Cover(Level) = quote {
		::s2rst::s2::RegionCoverer::new()
			.min_level(::s2rst::s2::Level::new(#Level))
			.max_level(::s2rst::s2::Level::new(#Level))
			.covering(&#Input)
	};
	atom Cap(Radius) = quote {
		::s2rst::s2::Cap::from_center_angle(#Input, ::s2rst::s2::Angle::from_degrees(#Radius))
	};
	atom Rect(Size) = quote {
		::s2rst::s2::Rect::from_center_size(#Input, #Size)
	};
	atom Union(Other) = quote { #Input.union(&#Other) };
	atom Intersect(Other) = quote { #Input.intersection(&#Other) };
	atom Difference(Other) = quote { #Input.difference(&#Other) };
	atom Contains(Point) = quote { #Input.contains_point(#Point) };
	atom Distance(Other) = quote { #Input.distance(#Other) };
	atom Area = quote { #Input.area() };
	atom Iterate = quote { #Input.iter() };
	atom Collect = quote { #Input.collect() };
	atom Map(Fn) = quote { #Input.map(#Fn) };
	atom Default = quote { #Input.unwrap_or_default() };
	atom Or(Fallback) = quote { #Input.unwrap_or(#Fallback) };

	shape Point(Lat, Lng) = quote {
		::s2rst::s2::LatLng::from_degrees(#Lat, #Lng).to_point()
	};
	shape Cell_From(Token) = quote {
		::s2rst::s2::Cell::from_cell_id(::s2rst::s2::CellId::from_token(#Token))
	};
	shape Cover_At(Region, Level) = Region |> Cover(Level);
	shape Parent_Cell(Cell) = Cell |> Parent;
	shape Child_Of(Cell, Index) = Cell |> Child(Index);
	shape Contains_Point(Region, Point) = Region |> Contains(Point);
	shape Distance_Between(A, B) = A |> Distance(B);
	shape Area_Of(Region) = Region |> Area;
	shape Union_Of(A, B) = A |> Union(B);
	shape Intersect_Of(A, B) = A |> Intersect(B);
	shape Difference_Of(A, B) = A |> Difference(B);
	shape Cap_Around(Center, Radius) = Center |> Cap(Radius);
	shape Rect_Around(Center, Size) = Center |> Rect(Size);
	shape Cell_Level(Cell) = Cell |> Level;
	shape Face_Of(Cell) = Cell |> Face;
	shape Cells_To_Tokens(Cells) = Cells |> Iterate |> Map(|Each| Each.to_string()) |> Collect;
	shape Genic_Default(Value) = Value |> Map(|Each| Each.to_string()) |> Default;
}

pub(crate) use V;
"#).expect("s2 local lexicon");

	let Out = Expand::Entry::Fn(r#"
use s2rst::s2::Point;

fn f(Lat:f64, Lng:f64, Token:&str, Region:&dyn ::s2rst::s2::Region, Point:Point) {
	let P = V!(Point(Lat, Lng));
	let C = V!(Cell_From(Token));
	let Parent = V!(Parent_Cell(C));
	let Inside = V!(Contains_Point(Region, Point));
	let Cover = V!(Cover_At(Region, 10));
	let Cap = V!(Cap_Around(Point, 5.0));
	let Cells = V!(Cells_To_Tokens(Region));
	let Text = V!(Genic_Default(Some(P)));
}
"#, &Local, "test.rs").expect("s2 expansion");

	assert!(
		Has(&Out, "::s2rst::s2::LatLng::from_degrees(Lat, Lng).to_point()"),

		"{Out}"
	);

	assert!(Has(&Out, "::s2rst::s2::CellId::from_token(Token)"), "{Out}");

	assert!(Has(&Out, "contains_point(Point)"), "{Out}");

	assert!(Has(&Out, "::s2rst::s2::RegionCoverer::new()"), "{Out}");

	assert!(
		Has(
			&Out,

			"::s2rst::s2::Cap::from_center_angle((Point), \
			 ::s2rst::s2::Angle::from_degrees(5.0))"
		),

		"{Out}"
	);

	assert!(
		Has(&Out, ".map(|Each| Each.to_string()).unwrap_or_default()"),

		"{Out}"
	);

	assert!(!Out.contains("V!("), "{Out}");
}

use Factory::Expand;

use crate::Support::Has::Fn as Has;
