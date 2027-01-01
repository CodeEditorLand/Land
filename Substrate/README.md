# Substrate

The shared substrate library: domain-neutral crates every Element may depend on
through its own `Cargo.toml`. `Kernel` is the common bottom library. The shared
crates include `Composite`, `Compositional`, `Connective`, `Console`,
`Constructive`, `Eliminate`, `Evidential`, `Fact`, `Factory`, `Hosted`,
`Identity`, `Kernel`, `Lexical`, `Operational`, `Projective`, `Pulse`, `Rail`,
`Reactive`, `Spatial`, `Store`, `Style`, `Syntactic`, `Tabular` and
`TestSupport`; `Factory` owns the nested `Lexeme` proc-macro crate.

The canonical type-system core is domain-neutral Substrate: `Carrier` owns
`Carrier<S: Sort>`, `Sort`, `Entity`, `Container<Subject: Kind>`,
`Notice<Subject: Kind>` (alias/Item role), `Row<Subject>`,
`Link<R>`/`Edge<R>` with closed relation markers, `Facet`/`Facets`,
`Channel`/`NoticeChannelRoute`/`NoticeChannelDelivery`, `Placeholder`,
`Atom`, `Universe`, `Nest`, `Term` and the Container measurement types;
the `Ontology` layer owns the Canonical Type Ontology model (`TypeDescriptor`,
`TypeRegistry`, `TypeGraph`, `TypeSchema`, `TypeInstance`, `TypeRelation`,
`TypeFamily`, `TypeCategory`, `MetaType`, `TypeRole`, `Capability`,
`UniversalType`). `Common::Notice` re-exports and
aliases this one owner and adds Common domain subjects. `Ontology::KindSeed`
registers every Substrate Kind marker as a classified `TypeDescriptor` row
(including the Alembic markers `AlembicFlowSubject`, `AlembicRegisterKind` and
`AlembicBenchmarkReportKind`), `AlembicModel` owns `AlembicFlow`/`AlembicRegister`/
`AlembicBenchmark`/`AlembicBenchmarkReport`/`AlembicTransformation` and Alembic
laws A1-A8 (36 closed laws total). `Store::Derived::Alembic`
(`Substrate/Store/Source/Derived/Alembic.rs`) persists the Alembic register as
the derived kinds `AlembicFlow` (codec tag 22, table `DerivedAlembicFlow`,
schema `Land.Derived.AlembicFlow/2`) and `AlembicBenchmarkReport` (codec tag 23,
table `DerivedAlembicBenchmarkReport`, schema
`Land.Derived.AlembicBenchmarkReport/2`), both produced by
`Maintain.Codegen.Alembic`; Maintain Validate `alembic-register` and Gate
`AlembicRegisterCheck` enforce the laws and freshness of the generated
`Documentation/GitHub/AlembicRegister.md` and
`Element/Common/TypeScript/{Interface,Function}/Alembic.ts` mirrors. Each converted Substrate crate exposes its
canonical `Container` rows through `Source/Carrier.rs` (`Composite`,
`Compositional`, `Console`, `Constructive`, `Eliminate`, `Factory`,
`Operational`, `Projective`, `Pulse`, `Reactive` and `Spatial`); record-shaped
crates fold onto `Evidential::Record::Row`. `Connective` is a retained empty
facade whose tests are integration tests for `Compositional`/`Operational`. See
[Container / Carrier Algebra](../Documentation/GitHub/ContainerCarrierAlgebra.md).

Rules:

- Substrate libraries carry no `Tauri` dependency; `redb` stays in `Store` and
  `Tabular`, and `OXC` parsing in `Eliminate`, `Style` and `Syntactic`. Element,
  Store, product and author names stay out of substrate APIs.
- `Hosted` owns the shared filesystem, JSON and Rust-source helpers (`walkdir`,
  `serde_json`, `quote`, `syn`).
- An Element depends on `Substrate/*` and on facts in the store, never on
  another Element.
- `Store`, `Tabular` and `Fact` depend on the domain-neutral `Carrier`/`Container`
  core and never on `Element/Common`.
- One owner per concept: no parallel row, link, facet, channel, placeholder,
  measurement, registry or cache model exists in any crate; superseded copies
  and shims are deleted in the same change that migrates their consumers.
- A substrate is extracted on its second consumer, with a behavioural or
  byte-identical gate.

---

**Project Maintainers:** Source Open
([Source/Open@Editor.Land](mailto:Source/Open@Editor.Land)) |
[GitHub Repository](https://github.com/CodeEditorLand/Land) |
[Report an Issue](https://github.com/CodeEditorLand/Land/issues)

---

## Reference Links 🔗

[Air]: https://github.com/CodeEditorLand/Air
[Cache]: https://github.com/CodeEditorLand/Cache
[Cocoon]: https://github.com/CodeEditorLand/Cocoon
[Common]: https://github.com/CodeEditorLand/Common
[Echo]: https://github.com/CodeEditorLand/Echo
[Editor]: https://github.com/DependencyCodeEditorLand/Editor
[Exchange]: https://github.com/CodeEditorLand/Exchange
[Grove]: https://github.com/CodeEditorLand/Grove
[Land]: https://github.com/CodeEditorLand/Land
[Maintain]: https://github.com/CodeEditorLand/Maintain
[Mist]: https://github.com/CodeEditorLand/Mist
[Mountain]: https://github.com/CodeEditorLand/Mountain
[Rest]: https://github.com/CodeEditorLand/Rest
[SideCar]: https://github.com/CodeEditorLand/SideCar
[Sky]: https://github.com/CodeEditorLand/Sky
[Vine]: https://github.com/CodeEditorLand/Vine
[Water]: https://github.com/CodeEditorLand/Water
[Wind]: https://github.com/CodeEditorLand/Wind
[Worker]: https://github.com/CodeEditorLand/Worker
