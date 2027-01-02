```rust
//! # Surface::Routes: the derived Routes table
//!
//! ## Contract
//!
//! - `ROUTE_DIGEST` and the route tables (`ROUTES` or `ROUTES_BASE` plus one
//!   per-capability table and `Routes()`) are derived from `Store::Route` rows
//!   and active rails.
//! - `MUST NOT` be edited by hand: `Build` regenerates the file from
//!   `Knowledge.redb` (mechanism: generated output).
//!
//! ## Limits
//!
//! - Only as current as the last `Build` run; an absent store emits empty route
//!   tables.
//! - A route naming an unknown or uncompiled capability fails the build.
//!
```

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
