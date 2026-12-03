# Issues #7 and #8 (2026-11-12)

Both open issue reproductions are fixed locally.

- #7: `private-access` uses semantic receiver references and local class
  scope identities to allow access through another instance explicitly typed
  as the enclosing class. Tests cover static factories, parameters, members,
  parentheses, inner/qualified classes, shadowing and enabling this rule alone.
  Cross-class and unknown-type receivers still report. General inference and
  cross-file type resolution remain outside this check.
- #8: the semantic builder records `getter`/`setter` leaf nodes as Read
  references in the property's class. Inline/multiline assignments, either
  accessor order and nested classes are covered. Unused helpers still warn.
- Cache version 13 discards earlier false positives; a CLI regression verifies
  cached/project and uncached results and that version 12 entries are rejected.

Changed the two rule implementations, semantic-rule enablement, cache version,
rule metadata, rule/spec docs and changelog. Added private-access, semantic
and cache regressions; updated the SARIF snapshot's rule description.
No public APIs or schemas changed. No integration work remains.

Validation:

- `cargo fmt --all --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace`: 711 passed, 1 existing Godot-dependent test ignored.
- `cargo test -p gdguard --no-default-features --features gdscript`:
  695 passed, the same test ignored.
- `cargo build --release --workspace`
- Release CLI, exact issue snippets in temporary files:
  `lint --format agent counter.gd` and `lamp.gd`, plus JSON for each;
  all return exit 0 with no findings.
- Release CLI, temporary copy of `tests/e2e/sample_project`:
  `lint --fix --format json .` fixes 7 problems in 3 files; repeating it
  leaves source unchanged, with 32 expected remaining issues and no parse errors.
- `git diff --check`

The pre-existing untracked `examples/lint-demo/` directory was left untouched.
