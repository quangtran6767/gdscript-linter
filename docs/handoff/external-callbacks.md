# External private callbacks

Implemented project-wide usage tracking for private callbacks referenced
through other objects, including scripts in excluded addon folders. This
fixes the netfox `_rollback_tick` false positive without special-casing
netfox or any callback name.

`ProjectAnalysis::method_users` is an additive public field:
`HashMap<String, HashSet<PathBuf>>`. Keys are method names and values are
the project-relative scripts referencing them. The rule ignores the declaring
file's on-disk entries when linting its buffer, so stale references cannot
hide newly unused methods.

Member calls and bound method references count, along with literal
String/StringName arguments to `call`, `call_deferred`, `callv`, `has_method`
and `Callable(object, name)`. Direct `self`/`super` references do not exempt
same-named methods elsewhere. References match conservatively by name,
without inferring a dynamic receiver's type; this can exempt multiple
same-named methods. Computed names still require a reasoned ignore.

Changed project analysis, the semantic rule, rule metadata, cache version
(12), project/cache regression tests, rule/spec docs and the changelog.
No formatter, CLI, JSON or configuration contract changed.

Validation:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: 701 passed
- `cargo test -p gdguard --no-default-features --features gdscript`: 685 passed
- Release build and a real game check with the netfox ignore removed.

The real-game ignore removal remains uncommitted for the user's review.
