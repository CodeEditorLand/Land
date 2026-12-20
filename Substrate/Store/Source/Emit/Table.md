```rust
// # Surface::@Table@: the derived @Table@ table
//
// ## Contract
//
// - `Table!` expands the store into `TABLE` (`"@Table@"`), `DIGEST`,
//   `COUNT`, `ALL` as `&[@Tuple@]`, `Walk` and @LookupRule@.
// - @LookupBullet@
// - `MUST NOT` be edited by hand: `Build/Surface` regenerates the file from
//   `Knowledge.redb` (mechanism: generated output).
//
// ## Limits
//
// - Only as current as the last `Build/Surface` run; an absent store emits
//   an empty `Rows` list.
// - @LookupLimit@
//
// Cohesive mechanism: the table constants and lookup are one generated
// store and walker; splitting would break the `Table!` expansion.
// Store: the rows below. Walker: Table! expands them into TABLE, DIGEST, COUNT, ALL, Walk and the lookup.
```
