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
`Container` and `Ontology` compose that core (the Canonical Type Ontology
layer: `TypeDescriptor`, `TypeRegistry`, `TypeGraph`, `TypeSchema`,
`TypeInstance`, `TypeRelation`, `TypeFamily`, `TypeCategory`, `MetaType`,
`TypeRole`, `Capability`, `UniversalType`). `Common::Notice` re-exports and
aliases this one owner and adds Common domain subjects. `Ontology::KindSeed`
registers every Substrate Kind marker as a classified `TypeDescriptor` row
(including the Alembic markers `AlembicFlowSubject`, `AlembicRegisterKind` and
`AlembicBenchmarkReportKind`), `AlembicModel` owns `AlembicFlow`/`AlembicRegister`/
`AlembicBenchmark`/`AlembicBenchmarkReport`/`AlembicTransformation` and Alembic
laws A1-A8 (36 closed laws total), and record-shaped crates fold onto
`Evidential::Record::Row`; `Connective` is a
retained empty facade whose tests are integration tests for
`Compositional`/`Operational`. See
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

[Air]: https://GitHub.Com/CodeEditorLand/Air
[Cache]: https://GitHub.Com/CodeEditorLand/Cache
[Cocoon]: https://GitHub.Com/CodeEditorLand/Cocoon
[Common]: https://GitHub.Com/CodeEditorLand/Common
[Echo]: https://GitHub.Com/CodeEditorLand/Echo
[Editor]: https://GitHub.Com/DependencyCodeEditorLand/Editor
[Exchange]: https://GitHub.Com/CodeEditorLand/Exchange
[Grove]: https://GitHub.Com/CodeEditorLand/Grove
[Land]: https://GitHub.Com/CodeEditorLand/Land
[Maintain]: https://GitHub.Com/CodeEditorLand/Maintain
[Mist]: https://GitHub.Com/CodeEditorLand/Mist
[Mountain]: https://GitHub.Com/CodeEditorLand/Mountain
[Rest]: https://GitHub.Com/CodeEditorLand/Rest
[SideCar]: https://GitHub.Com/CodeEditorLand/SideCar
[Sky]: https://GitHub.Com/CodeEditorLand/Sky
[Vine]: https://GitHub.Com/CodeEditorLand/Vine
[Water]: https://GitHub.Com/CodeEditorLand/Water
[Wind]: https://GitHub.Com/CodeEditorLand/Wind
[Worker]: https://GitHub.Com/CodeEditorLand/Worker
