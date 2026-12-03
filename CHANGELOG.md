# Changelog

This file documents the changes made to the formatter with each release.

## Unreleased

### Fixed

- Recognize Godot's `_notification` callback in `unused-code` (#9).
- Accept container annotations that match known Godot API results, including ray hits, shape hits and parsed JSON (#10).
- Keep the blank line that separates class documentation from the first member when reordering declarations (#11).
- Allow private member access through another instance explicitly typed as the enclosing class, including static factories and equality methods (#7).
- Count `set = _setter` and `get = _getter` property clauses as function references so `unused-code` no longer suggests removing their accessors (#8). Invalidate older cached findings for both fixes.
- Recognize external private callback references across project scripts, including excluded addons, so netfox's `_rollback_tick` callbacks no longer need an `unused-code` ignore. Member references, literal reflective calls and `Callable` targets count as uses; ordinary unused helpers still warn. Invalidate older cached results.

## Release 0.28.1 (2026-11-12)

### Fixed

- Preserve adjacent variable declarations and intentional variable groups when `declaration-order` fixes an unformatted file (#1).
- Load scripts after Godot registers autoload singletons, avoiding false `godot-error` diagnostics for valid singleton access (#2).
- Resolve `uid://` autoload entries through resource UID metadata so autoload scripts remain exempt from `missing-class-name` (#3).
- Recognize GDScript's `_static_init` callback and order MainLoop's `_initialize` and `_finalize` with built-in virtual methods (#4).
- Include the cast suffix when wrapping parenthesized expressions, and use the resolved lint width when formatting fixes (#5).
- Invalidate cached diagnostics and reorder edits from before these corrections.

### Added

- `type-annotations` (warning, no fix) requires explicit types for function/lambda returns, parameters, variables, constants, loop variables, signal parameters and Array/Dictionary arguments. `allow_inferred = true` permits `:=`; explicit `Variant` is allowed.
- Related checks now share `naming-convention`, `unused-code` and `redundant-expression`, reducing the built-in catalog from 45 to 29 entries including the new typing rule. Existing check IDs remain supported in config, overrides, CLI disables, ignores, unsafe-fix allowlists, explanations and baselines. Grouped JSON issues add an optional `check` field.

### Changed

- `type-annotations.allow_inferred = true` also permits implicit loop-variable typing. Strict mode still requires loop annotations; function/lambda signatures, container types and class-name requirements remain unchanged. Cache version 9 drops older loop diagnostics.
- `prefer-squared-distance` defaults to info instead of warning; its fix remains unsafe.
- Cache version 8 invalidates results predating consolidated rules and type annotations.

### Added

- Linter: `[fix] format = true` in `gdguard.toml` makes `lint --fix`/`--fix-unsafe` format every checked file (with the formatter's structure check), so agents never fix formatting by hand. The summary adds `, formatted K files`.
- Linter: five built-in rules learned from a working game project: `single-line-container-type` (error, safe fix; Godot rejects a line break inside `Array[...]`/`Dictionary[...]` types but the parser accepts it), `prefer-is-empty-call` (info, safe fix), `prefer-squared-distance` (warning, unsafe fix), `prefer-array-method` (info, unsafe fix: loops to `any`/`all`/`filter`/`map`/`assign`) and `prefer-unique-node-name` (info, unsafe fix: `$Path/Node` to `%Node` for the scene's unique nodes).
- Linter: `[fix] unsafe = true` or `unsafe = ["rule-id", ...]` makes `lint --fix` (and the agent hook) apply those unsafe fixes too.
- Project API (additive): `ProjectAnalysis::scene_unique_nodes` and `ProjectAnalysis::non_root_scripts`.
- Linter: `lint --format agent` prints short text for coding agents: each issue's location, rule and message, its source line, help and fixes, then one summary line. The Claude Code hook uses it by default (`GDGUARD_HOOK_FORMAT=json` restores the JSON report).
- Linter: default warning `declaration-order` shares the formatter's top-level reorder plan; fixes formatted and unformatted files without reformatting declaration bodies, preserves comments, annotations and regions, and requires unsafe fixes for reversed initializer dependencies. Files with disabled formatting regions or top-level `@warning_ignore_start`/`@warning_ignore_restore` annotations are reported without a fix.

- Linter: new built-in rules `duplicate-class-name`, `missing-class-name` (autoloads exempt; unsafe fix adds a free PascalCase name), `scene-connection-missing-method`, `missing-resource-path`, `prefer-uid-path` (safe fix to the resource's `uid://`), `self-assignment`, `unreachable-code`, `duplicate-dictionary-key` and `godot3-syntax` (safe/unsafe fixes for `tool`, `onready`, `export`, `yield`, `instance()` and string-method `connect`).
- Docs: `docs/rules.md` documents every built-in rule (level, fix, why, bad and good examples), linked from the README; a test keeps it in sync with the rule metadata.
- CLI: optional Godot check. `lint --godot <PATH>` or `GDGUARD_GODOT` loads the linted scripts in headless Godot 4 once per project and reports its errors as `godot-error`, after fixes are written.
- Project API (additive): `ProjectIndex::has_member_in_script`, `ProjectIndex::scripts_declaring`, and `ProjectAnalysis` scene connections, connected methods, UID maps and scene root scripts.

### Fixed

- `declaration-order`: check every member-variable dependency pair, including bare identifiers, `self.member`, static/onready variables and variables whose numeric position stays unchanged. Safe fixes no longer move an initializer ahead of a variable it previously read after initialization.
- `declaration-order`: reorder unformatted files using original source slices with deterministic spacing, preserving bodies, attached comments/annotations, region boundaries, inline extends and trailing file text. Messages name exported/static/onready variables precisely.
- Cache: invalidate original W10 results so incorrectly classified safe reorder fixes cannot be reused.

### Changed

- Docs: shorter README Rules section links the complete 40-rule reference and custom-rule guides.
- Cache: invalidate pre-W10 results and track formatter EditorConfig settings for cached declaration-order fixes.

- Linter: two scripts with the same `class_name` no longer stop `lint` with exit 2. Both are linted, `duplicate-class-name` reports them, and the ambiguous name resolves to Unknown.
- Linter: `unused-private-function` counts methods named by `.tscn` connections as used.
- Fix engine: a file with syntax errors is fixed when the allowed fixes together remove every syntax error (for example Godot 3 keywords); otherwise it stays unchanged as before.
- Cache: the project digest covers every project file path and `.tres`, `.uid` and `.import` contents, so new resources and UIDs invalidate cached results.

- CLI: project-wide unused-signal checks include script and scene connections; unknown-member-on-project-class reports only provably missing members of explicit project types.
- CLI: actionable parse-error diagnostics prevent malformed source from appearing clean; tolerate Godot's valid empty enums.
- CLI: generated 1000-file cold/warm benchmark, signal-scene cache invalidation and an automated agent safe-fix/manual-repair/re-lint test.
- Release: noninteractive dry-run/package helper, CLI and legacy alias archives, native assets, type declarations and example rules; tag-triggered workflow creates a reviewable draft.
- Docs: short CLI-first README, migration, FAQ and release guide.

- Optional stdio LSP diagnostics, UTF-16 positions, versioned quick fixes/fix-all and config reload, sharing the CLI pipeline.
- Optional path-aware Godot lint/fix APIs, guarded individual edits, config caching and lint panel; legacy lint_gdscript remains available. Native/LSP parity is covered on every sample script.
- Linter: unused-variable, unused-private-function, shadowed-variable, unused-local-signal and assigned-but-never-read semantic rules, with conservative exemptions and reviewed unsafe/suggestion fixes.
- Linter: cached project index, autoloads, inheritance-aware member lookup and JS project bindings; project changes invalidate dependent lint-cache entries.
- Linter: three additional JS example rules, a complete JS guide and checked type examples. Optional Project.root supports exact autoload owner comparisons.
- Linter: lexical semantic model with scopes, declarations, captured variables, resolved references and stable debug dumps; models are built once for custom-rule checks.
- Linter: sandboxed JavaScript custom rules, lazy syntax-node/fixer/semantic APIs, config options, embedded tests, and example max-function-params/no-empty-function rules. Runtime failures report script-error; JS is optional via the js-rules feature.
- Internal: freeze semantic/project contracts and the documented JS rule type declaration; add optional default-enabled `js-rules` and pinned QuickJS/LSP dependencies for the next implementation waves. The subsequent W5–W8 entries above describe the completed implementation.
- Linter: ignore comments support `gdguard-ignore-file`, multiple rule IDs, and ` -- reason`; strings cannot accidentally suppress diagnostics. New `unused-ignore` warning offers safe cleanup and is included in explain/list-rules metadata.
- Linter: `--baseline` / `--update-baseline` and `[lint].baseline` track existing issues with line-text fingerprints; JSON includes `summary.baseline_hidden`.
- Linter: GitHub Actions annotations (`--format github`) and SARIF 2.1.0 (`--format sarif`) with UTF-16 columns.
- Linter: deterministic parallel linting and a project-local lint cache; `--no-cache` skips cache reads and writes.
- Linter: Claude Code PostToolUse hook, skill and agent instructions, with a Python fallback when jq is unavailable.
- Linter: user guides for configuration, custom rules, baselines, agent integration and CI; executable YAML documentation examples and end-to-end reporter/baseline checks.
- Linter: every built-in rule now reports a precise start and end position and a `help` text with how to fix the issue (naming rules suggest the corrected name).
- Linter: new `--max-warnings <N>` option: warnings only fail the run when there are more than N.
- Linter: `lint --pretty` now lists files in a stable, sorted order.
- Linter: projects can configure the linter with a `gdguard.toml` file (rule levels and options, excluded files, per-folder overrides). The linter uses the nearest one above each file, or the file given with `--config`. Unknown keys and rule ids are reported with the file and key.
- Linter: new `--format` option with `pretty` (source snippet with carets, help and fix hints, and a summary), `compact` and `json` (stable schema for tools and AI agents).
- Linter: custom YAML rules in `[custom_rules].paths` run alongside the built-in rules, with metavariables in messages and fixes. Their levels are set in `[rules]` like built-in rules, and `--disable` accepts their ids.
- Linter: new `gdguard test-rules [RULE_DIR]` command runs the `tests` in custom rule files, including fix output and idempotency checks.
- Linter: starter custom rule pack in `examples/rules/`: `prefer-is-empty`, `prefer-not-is-empty`, `no-get-node-in-process`, `prefer-preload-const`, `no-godot3-yield`, `no-string-connect`, `no-print-left`, `prefer-is-instance-valid`.
- Linter: new `lint --fix` and `--fix-unsafe` options apply automatic fixes, over several passes, and never write code that doesn't parse (a fix that would break the code is reported as `fix-failed`). Files that were formatted stay formatted.
- Linter: new `lint --diff` option prints the fixes as a unified diff without writing files.
- Linter: new `lint --stdin-filename <PATH>` option reads the source from stdin and uses PATH for the config and output; with `--fix` it prints the fixed source.
- Linter: `unnecessary-pass` and `no-else-return` now have safe fixes, and `unused-argument` has an unsafe fix (prefix the name with `_`).
- Linter: `gdguard explain <rule>` shows a rule's rationale, examples, severity and fixability, for built-in and custom rules.
- Linter: `lint --list-rules` shows descriptions, severities and fixability, and includes custom rules; `--list-rules --format json` prints them as JSON.
- Linter: `gdguard init` sets up a project with a commented `gdguard.toml` and an example custom rule.

### Changed

- Product/package/crate/executable renamed to gdguard, native library to gdguard_gdextension and singleton to GDGuard; keep gdscript-formatter as a compatibility binary and legacy formatter settings/hook IDs.
- CLI/AI-agent workflows are the primary product; IDE/Godot integrations are optional compatibility features.
- --no-cache, stdin and fix/diff runs also skip project-summary cache reads and writes.

- Linter: `lint --list-rules` lists rules sorted by id, with their default severity and fixability.

- Linter: `lint` exit codes are now 0 (no problems), 1 (problems found) and 2 (usage, config or file errors). Invalid `--disable` rule names and "no GDScript files found" now exit with 2 instead of 1.
- Linter: the default output is now `pretty` in a terminal and `compact` (`file:line:col: severity [rule] message`) otherwise. This replaces the old `file:line:rule:severity: message` output; scripts that parse it should use `--format compact` or `--format json`. The Godot addon now uses `--format compact`.
- The minimum supported Rust version is now 1.89 (needed by the custom rule engine's dependencies).

### Reserved

- No reserved linter subcommands remain.

## Release 0.28.0 (2026-10-31)

### Added

- Linter: add support for stdin (#327)
- The reorder code option now preserves code regions and reorders within each region separately. This gives you more control over your code structure if you want different things grouped together. If you don't use code regions, the option works like before (#149)

### Fixed

- Linter: respect the EditorConfig indentation size when checking line lengths (#318)
- Keep parenthesized lambda parentheses next to the lambda body when they are followed by an attribute call (#364)
- Fix formatter giving parse error on a file using `$%` for getting nodes (#363)
- Fix formatter not supporting node paths like `%node/%node` or `%node/$node` (#363)
- Fix a long constructor definition not wrapping like other functions (#370)

## Release 0.27.0 (2026-09-25)

### Added

- Add `--debug`/`-d` to print the formatter configuration applied to a given file (#362)
- Godot addon: Add max line length setting for formatting (merged the old linter max line length setting with this) (#316)

### Fixed

- Fix `@export_category` annotations sometimes wrapping with variables on a single line (#358)
- Fix export annotations not being indempotent when followed by variable with inline setter or getter (#361)
- Godot addon: Fix editor config not getting applied (#315, #316)

## Release 0.26.2 (2026-09-20)

### Fixed

- Fix parse error when annotation and a const variable are on the same line (#329)
- Fix export subgroup annotation wrapping the next property on the same line (#358)
- Fix reordering moving exported variables below regular variables when their annotation is on a separate line (#347)
- Fix disabled formatting regions preventing surrounding function definitions (and more generally, some surrounding block start lines) from formatting normally (#350)

## Release 0.26.1 (2026-09-15)

### Fixed

- Linter: Allow signal names that start with _ to be considered as snake_case (#356)
- Fixed functions with multiple lines of arguments using method calls at the end of a chain with multiple object arguments resulting in a strange format (#349)

## Release 0.26.0 (2026-09-13)

### Added

- Godot addon: Added a new quick setup wizard that appears when first enabling the addon (thanks @NoahGreer)

### Fixed

- Fixed format and reorder commands having a different result with blank lines around regions containing functions (#337). The formatter will now apply blank line rules across region markers.
- Fix long parenthesized expression chained with a method call in an assignment, not wrapping past the max line length (#338).
- Fixed line length calculation for long expression chains with subscript accesses and other cases like attribute access with parenthesized expressions (#342)
- Fixed ternary expression with a single line continuation being split before the `else` branch which could cause invalid GDScript (#336)

## Release 0.25.0 (2026-09-06)

### Added

- Added `--verbose` option to print one line per formatted file (#227)

### Changed

- Removed space between lambda function name and parameter list
- Force @export and @onready annotations to stay on the same line as a variable, but keep other annotations separate, including annotations on local variables (#333)
- Stop trying to format any code containing parse errors. Until now we tried to still format definitions around the code with errors, but this can lead to cases where the formatter produces invalid code
- Add line wrapping for annotation arguments (#330)

### Fixed

- Fixed an extra comma being inserted after a trailing comment in a lambda function argument (#304)
- fixed certain export annotations being moved out of their respective groups (#308)
- Preserve up to one blank line used to group elements in "containers" like enums
- Fixed losing blank line between statements in a body if the previous statement has an inline comment (#320, thanks @Buitragox for the fix)
- Fixed various edge cases with ignored directories: paths are now normalized before comparison
- Fixed special get syntax with parentheses having an extra space (#314)
- Output warnings to stderr when using reorder and safe mode together (#332)
- Removed the space between `...` and variadic parameter names (#331)
- Fixed incorrect indentation for match patterns using `and` or `or` (#328)

## Release 0.24.0 (2026-07-25)

### Added

- You can now exclude files and folders using the `--exclude/-x` flag or `gdscript_formatter_exclude` in your editorconfig files (#299)

### Fixed

- Fixed edge case when a lambda is at the end of an argument list and ends with a match statement, causing the formatter to insert a trailing comma (#301)
- Fixed a case of a long function definition that would not wrap on multiple lines despite being a little over 100 characters (#300)
- Fixed a multiline argument in a function call that's not at the end of a chain of function calls forcing explicit line continuations for the rest of the chain (#298)


## Release 0.23.0 (2026-07-24)

### Added

- Handle Tree-sitter parse errors gracefully, preserve declarations with parse errors while formatting valid code around them (#279)

### Changed

- Force short lines that were manually wrapped on multiple lines with commas to merge back into one line when they fit within the max line length (this behavior was a leftover from the old formatter implementation)
- Changed editor settings for safe and reorder mode; they're now a single format mode
- Deprecated `--safe` flag, renamed into `--verify-structure`

### Fixed

- Fix type casts with type subscripts wrapping when placed at the end of long lines (e.g. `[long, array] as Array[SomeType]`)
- Fix icon annotation being reordered below class_name when extends was before class_name (#295)
- Godot addon: Fix error when running the formatter with both safe and reorder mode active; they're now mutually exclusive in the editor settings (#286)

## Release 0.22.2 (2026-07-22)

### Fixed

- Fix long ternaries without pre-existing backslashes or delimiters formatting in a way that GDScript doesn't parse (the formatter will now add parentheses around the expression and indent it) (#293)
- Fix non-parenthesized lambda can lead to a parse error when not parenthesized or followed by other arguments (#292)
- Fix max_line_length in .editorconfig ignored when linting (#272)


## Release 0.22.1 (2026-07-22)

### Fixed

- Make sure to keep tool at the top of the script, above class_name and extends (#285)
- Fixed generic type parameters breaking across lines (#283)
- Fixed is not being lost in a parenthesized expression (#284)
- Fixed conditional expression keyword detection to avoid breaking after `if`/`else` keywords (#291)
- Fixed lambda functions inside parentheses inside an argument list resulting into invalid syntax (#287)
- Fixed formatting not idempotent for this pattern: `await (call(lambda).chain(...))` (#281)
- Godot addon: Fixed performance issues when typing on Steam version of Godot (#262)

## Release 0.22.0 (2026-07-21)

### Added

- Added a profiling option to the benchmark script compatible with the samply profiler

### Changed

- Implemented new balanced line wrapping algorithm for long chains of expressions, including operations and boolean expressions
- In chains of properties and method calls, the formatter will now try to preserve chains like a.b.c with long argument lists or nested lambdas. It will favor breaking the arguments in parentheses over breaking the chain into multiple lines
- Specified the definition for continuation lines and changed function calls and other statements and expressions to use a single extra indent instead of two by default
- Always force lambda functions to have a line return after the function declaration, like regular functions

### Fixed

- Conditions that exceed max-line-length by only a few columns get backslash + attribute-dot wrapping instead of the parenthesized and-wrap used for larger overflows (#270)
- Fixed --reorder-code detaches trailing comments from top-level declarations and re-attaches them above the following declaration (#271)
- Fix empty lines removed between conditional blocks (#276)
- Fix editorconfig ignored when running from stdin (#275)
- Fix code getting modified/comments getting mangled with operators in multiline chains of binary operator expressions (#278)
- Fix Extra space is added after ! in if statements (#277)

## Release 0.21.0 (2026-07-16)

### Added

- Implement automated line wrapping with a configurable max line length option (#187)
- Add EditorConfig support to share formatting settings across devices or a team (#244)
- Add option to preserve leading indentation within code blocks (#151)
- Add a way to disable the formatter on code regions (Thanks @discordier!)
- Allow configuring the number of blank lines between functions (#249)
- Allow configuring the number of extra indents in continuation lines
- Add support for files using Unicode identifiers (accents, Japanese, Chinese, Hebrew, etc.) (#255)
- Add an option to prefer a single or double quotes for strings (#193)

### Changed

- Complete rewrite of the code formatter to make it more robust and much faster too (#250, #72)
- Refactor post-processing to use a visitor pattern with AST edits instead of regex-based processing (#220)
- Remove all `unwrap()` calls from the project and follow stricter linting rules (#145)
- Remove multiple third-party dependencies and greatly improve compilation speed
- Improve performance by an order of magnitude (10x to over 50x speedup depending on the case)
- Always lay enums vertically (one member per line) (#266)

### Fixed

- Fix formatter issue with extra space in front of `class_name` (#235)
- Fix wrong `@annotation` formatting inside an inner class (#245)
- Fix `--reorder-code` detaching per-function `@warning_ignore(...)` from its function in scripts without a `class_name`/`extends` header (#242)
- Fix wrong region order in inner classes (#247)
- Fix `lint loop-variable-name` for unused variables (#225)
- Fix `if` statement and comment line getting dedented in nested code blocks (#190)
- Fix formatting with vs without `--reorder-code` not being idempotent in some situations (#207)
- Fix code inside dedented region comments getting dedented too: region comments will now indent into the code (#172)
- Fix dedented comment in a block's body (function body, loop body, if statement body...) causing following lines in the block to be dedented too (#252)
- Preserve up to 1 blank line between consecutive declarations when reordering (#268)
- Godot addon fixes:
  - Fix formatter undoes any changes in script if they have not been saved (#243)
  - Fix "Uninstall Formatter" command doesn't exist message (#189)
  - Fix installing the binary formatter on Mac M1 with ARM installs wrong x86 binary (#248)


## Release 0.20.1 (2026-05-26)

### Fixed

- Fix missing space between `extends` and `class_name` when they're on on one line (#209)
- Fix `if` statements inside of lambdas causing parse errors after formatting (#201)
- Fix nested dictionaries using `=` for key-value pairs missing a space in some cases (#136)
- Fix annotated signals in inner classes failing to parse, causing broken formatting (#195)

## Release 0.20.0 (2026-05-20)

### Added

- Support for recursive directory formatting (#227)
- Default to formatting current directory when no files are specified (#227)
- List unformatted files when running the `--check` option (#228)
- Only write files when the formatter actually modified them to avoid unnecessary disk writes (#229)
- Support for line breaks in chained function calls (#230)

### Fixed

- Fix multiline parenthesized expression spacing and indentation in some continuation expressions (#231)
- Fix semicolons being removed within comments (#233)
- Godot addon: Fix incorrect tooltips on last menu items (#232)

### Changed

- Simplify and clean up CI, pin dependency versions, swap a community dependency for the official `gh` program
- Complete and clean up release script to facilitate new releases


## Release 0.19.0 (2026-04-11)

### Added

- Backslash line continuations are now indented with 2 extra levels, following the official GDScript style guide (#218)
- Bitwise binary operators (`&`, `|`, `^`, `~`, `<<`, `>>`) are now accounted for in line wrapping (#213)
- Godot addon: restored the lint icon in the left column (#206)
- Godot addon: added an option to select ignore directories for format-on-save (#191)
- Reorder: added support for `Control` virtual built-in methods, refactored to be a bit less wasteful (#184)
- Reorder: Added `_unhandled_key_input()` to the list of built-in functions (#194)

### Fixed

- Regression: multiline lambda indentation broken when there were blank lines before (#219)
- Godot addon: fixed error when format-on-save is enabled and a tool script is actively running (#196)
- Godot addon: fixed lint results being parsed incorrectly on Windows (#200)
- Godot addon: fixed plugin menu button style to match other topbar buttons (#216)
- Godot addon: fixed lint line length and some lint rules being ignored (#178)

### Changed

- README: updated project description, added features section, and updated installation instructions including Windows via Scoop (#203)
- README: fixed references from `gdscript-format` to `gdscript-formatter` (#205)

## Release 0.18.2 (2025-12-05)

### Fixed

- Reorder mode: region end comments being attached to the wrong function
- Formatting @abstract methods with trailing semicolons

## Release 0.18.1 (2025-11-25)

### Fixed

- `if/elif/else` statements on single lines wrapping incorrectly (#175)
- Godot addon: support for non-English characters

## Release 0.18.0 (2025-11-18)

### Added

- Godot addon: allow using both reorder code and safe mode together

### Fixed

- Safe mode: search for `extends_statement` node instead of accessing it by index (#174)
- Multiline lambdas in ternaries having too much indentation and getting a parse error
- Remove version number from Godot addon zip in releases (it was breaking download links)

## Release 0.17.0 (2025-11-10)

### Added

- Version number now included in release artifacts

### Changed

- CI: updated the release workflow to ensure the build completes before creating a release

## Release 0.16.1 (2025-11-10)

### Fixed

- Godot addon: Use standard output mode to avoid overwriting the file on disk

### Changed

- Moved make_release and benchmark scripts to src/bin folder to avoid build errors

## Release 0.16.0 (2025-11-09)

### Added

- Safe mode support for reorder code to verify syntax tree integrity after reordering

### Changed

- Godot addon: safe mode is now enabled by default
- Improved handling of lists with leading commas and inline comments

### Fixed

- Reorder code: fixed inline comments wrapping to separate lines
- Added test case for comma after lambda function argument

## Release 0.15.0 (2025-11-09)

### Added

- Icon for the program and the Godot addon

### Changed

- Updated `topiary-core` to v0.7.0
- Updated GDScript parser; added test for comments inside dictionaries

### Fixed

- Safe mode: fixed panic when annotation doesn't have a name
- Fixed reorder mode dropping class-level `@abstract` annotation
- Fixed reorder mode dropping trailing comments and reordering comments in exported declarations
- Godot addon: fixed shortcut not working
- Added test case for indented comment at the end of a function body

### Meta

- Applied clippy fixes

## Release 0.14.0 (2025-10-10)

### Added

- Linting support to the Godot addon
- Instructions on how to use the formatter in VSCode to the README
- CI action to run tests on push
- CI job to package the Godot add-on to zip it automatically on releases
- Remove trailing whitespace when formatting (outside of strings)

### Changed

- Removed alphabetic reordering when using the --reorder-code option

### Fixed

- Comment indentation test case

## Release 0.13.1 (2025-10-07)

## Fixed

- Fixed an issue preventing the program from building and releasing the latest version.

## Release 0.13.0 (2025-10-06)

### Added

- `max_term_width` configuration option now set to 120 characters by default

### Changed

- Improved `--help` and `-h` output for better clarity
- Updated the tree-sitter GDScript parser to the latest version
- Function annotations now preserve input formatting and allow inline annotations with function definitions

### Fixed

- Safe mode no longer moves inline annotations in functions
- CI: Removed rust cache as it cannot work for the current build process
- Fixed issue with comments dedented from a function body causing next lines to be dedented too
- Fixed reorder mode dropping comments in one edge case (multiple commented lines at different indent levels at the end of a function)

## Release 0.12.0 (2025-10-03)

### Added

- New `lint` command with 17 code style and quality rules and warnings to help catch common issues
- File name is now printed when formatting a single file

### Changed

- Updated documentation to consistently use `gdscript-formatter` instead of `gdscript-format`

### Fixed

- Annotations not being parsed correctly in safe mode

## Release 0.11.1 (2025-10-01)

This release fixes issues with class docstring formatting and comments at the end of functions most notably.

### Added

- Idempotence checks to all tests to ensure formatted code remains unchanged when formatted again
- Test cases for trailing comments and await expressions

### Fixed

- Docstrings being incorrectly attached to classes instead of following statements during code reordering
- Comments at the very end of functions being incorrectly moved to a new line
- Await expressions being incorrectly formatted when used with `not`

## Release 0.11.0 (2025-09-29)

This release improves the formatter's performance by up to 10% compared to previous release, fixes several issues with safe mode, and refines the handling of docstrings and region.

### Added

- Formatting support for class documentation comments
- Improved spacing logic for inline comments in cases where we need to apply two lines of spacing

### Changed

- Improved the performance of `class_name` and `extends` queries
- Updated safe mode help message to warn about rare cases where it may not catch all formatting issues

### Fixed

- Safe mode incorrectly parsing `extends` statements as children of `class_name` statements
- `#endregion` comments immediately following `#region` comments being collapsed
- Missing empty lines between class documentation comments and following statements
- Multiple empty lines after `extends` statements (now we ensure there is only one empty line)
- Godot add-on: Download URL for Windows users failing due to incorrect file extension
- Failing reorder test cases were cleaned up and corrected

## Release 0.10.1 (2025-09-28)

### Changed

- Restored and added code reordering test cases

### Fixed

- Edge cases with class name and extend wrapping not being enforced on two lines
- Reorder mode dropping region comments and RPC annotations
- Some multiline strings being parsed incorrectly
- Class docstring first line being moved incorrectly during reordering
- Typed dictionaries function return types not formatting correctly
- Region comments not attaching to the correct code block after reordering

## Release 0.10.0 (2025-09-27)

This release introduces a Godot addon to integrate the formatter with the Godot editor and fixes several formatting edge cases.

### Added

- Godot addon in which you can:
  - Install and uninstall the formatter directly from within the Godot editor
  - Access issues and documentation
  - Use the formatter, reorder code, and format on save
  - Change formatter settings
- Reference to the AUR package in the README

### Changed

- Changed formatting for `class_name` declarations with `extends` to wrap on two lines (following the official style guide)

### Fixed

- Newlines being incorrectly removed in multiline ternary expressions
- Formatting issues with `extends` when the class name is under 3 characters long
- Missing line returns between multiple match patterns on a single line

## Release 0.9.1 (2025-09-25)

This is a minor release that adds Nix support and fixes several edge cases with output formatting and comma handling. It also prepares for support for the formatter from within Godot.

### Added

- Nix flake support to use the formatter on NixOS

### Changed

- Release artifacts now only include zip files instead of both zip and tar.gz (this is needed to support auto-install in Godot)
- Removed cleanup for lines containing only whitespace

### Fixed

- Progress messages appearing in output when using the `--stdout` option
- Dangling commas sometimes being incorrectly moved inside strings
- Various edge cases in post-processing formatting

## Release 0.9.0 (2025-09-25)

This release focuses on performance improvements and adds support for formatting multiple files at once.

### Added

- Support for formatting multiple files at once
- Multi-threading when formatting multiple files for better performance

### Changed

- Improved performance on long GDScript files by 5 to 10%
- Don't parse code multiple times when using `--safe` flag
- Reuse parser instances and trees to reduce memory allocations
- Updated dependencies to latest versions
- Updated Zed editor configuration instructions

### Fixed

- Fixed commas ending up dangling on separate lines in some cases (after lambdas in function calls, arrays, and dictionaries)
- Don't modify original syntax tree for safety checks

## Release 0.8.1 (2025-09-23)

### Changed

- Shifted to a fork of the GDScript parser to allow addressing upstream issues sooner

### Fixed

- Incorrect formatting of functions defined inline with class definitions
- Space added in function parameter type inference
- Support for annotations in match patterns
- Support for conditional expressions in match statements
- Comments sometimes being aligned to the previous line indentation level instead of the current one in functions and classes
- Definitions inline with a class definition not being wrapped to a new line

## Release 0.8.0 (2025-09-22)

This release adds a safe mode to help make the formatter more resilient, and adds configuration instructions to integrate it into Zed, Helix, and JetBrains Rider.

### Added

- Syntax tree verification option (`--safe`) to catch formatting issues early
- Instructions to integrate the formatter into JetBrains Rider
- Two blank lines between functions/inner classes and following variable, signal, enum, or constant declarations

### Fixed

- Space after bitwise NOT being incorrectly added
- Comma placement after multiline arrays
- Trailing comma being added to multiline preload calls (GDScript does not support trailing commas in this case)

## Release 0.7.1 (2025-09-21)

This release brings two hotfixes and adds configuration instructions for two editors.

### Added

- Instructions to integrate the formatter into the Zed and Helix editors

### Fixed

- Regions being erased during formatting
- Inline comments in function calls being misplaced

## Release 0.7.0 (2025-09-19)

This release improves formatting consistency for dictionaries, arrays, and function parameters, and fixes several edge cases related to variable declarations and class definitions.

### Added

- Space after comma between types in typed dictionary type hints
- Space after the opening brace and before closing braces of single line dictionaries
- Trailing commas in arrays, dictionaries, enums, and function parameters
- New line before enums closing brace
- Removed trailing comma in singleline arrays/dictionaries/enums/functions

### Fixed

- Variable declaration after function getting placed inside function (or class)
- Incorrect formatting when a declaration immediately follows an extends statement in an inner class

## Release 0.6.0 (2025-09-19)

This release improves formatting consistency and fixes several edge cases related to spacing, comments, and function/class definitions.

### Added

- Space after commas in setter and getter declarations
- Two blank lines before annotated functions

### Changed

- Improved the detection and removal of dangling semicolons
- Removed unnecessary topiary rule for `@tool` annotations

### Fixed

- Functions with a single statement on a single line (e.g., `func a(): pass`) being incorrectly merged with the following function
- Class definitions placed next to one another losing line breaks between them
- Inline comments after annotations being misplaced
- Comments in arrays and dictionaries being incorrectly formatted in some cases
- Comments in enums being misaligned in some cases

## Release 0.5.1 (2025-09-18)

This release fixes critical bugs that could cause data loss during formatting.

### Added

- Formatting support for pattern guards (syntax: `a when b:`)
- Test cases for string literals to prevent regressions

### Changed

- Added warning in README about using version control systems when formatting code to prevent data loss

### Fixed

- StringName strings (`&"TextHere"`) being erased during formatting
- NodePath strings (`^"Path/To/Node"`) being erased during formatting

## Release 0.5.0 (2025-09-18)

This release greatly improves the performance of the formatter, which makes it feel even snappier than before. The time to format is divided by up to 2.

### Added

- Support for multiline function calls with correct indentation
- Option to reorder GDScript code according to the official style guide
- Benchmark script to test the formatter's performance on small and large files (run `cargo run --bin benchmark --release`)

### Changed

- Updated GDScript tree-sitter parser and tree-sitter library to the latest version, bringing a big performance improvement (up to 30%)
- Optimized release builds with lto compile flags (this brings a 10-20% speed improvement)
- Improved vertical spacing between class-level declarations to add two lines even if there are docstrings
- Improved module documentation and docstrings
- Vertical spacing logic to account for multi-line comments/docstrings before definitions
- Refactored formatter to use more idiomatic Rust (the formatter is now a struct and multiline module comments are docstrings)
- `gdscript-formatter` is now the default binary for `cargo run`

### Fixed

- Loss of node names/paths in `%` and `$ get_node` syntaxes
- Leading space before `not` being lost during formatting in the expression `not in`
- Line continuation markers being lost upon formatting
- Incorrect GitHub URLs in README (#15)

## Release 0.4.0 (2025-09-10)

### Fixed

- Trailing comments at the end of functions were being wrapped on a new line. They're now preserved at the end of the function line.

### Changed

- Updated to latest version of the GDScript parser with adapted queries for new body node in setters and getters
- Added test case for trailing comments at the end of functions to ensure correct formatting

## Release 0.3.0 (2025-09-04)

### Added

- Print the help message if there are no arguments or piped input

### Fixed

- Semicolons: wrap statements on multiple lines when needed, preserve indentation in code blocks
- Inline comments after colons wrapping on another line

### Changed

- Make tests run much 3 to 4x faster and greatly improve output diff
- Use cargo configuration to strip debug symbols from release binaries

## Release 0.2.0 (2025-08-23)

### Added

- Support for multi-line wrapping of function parameters with extra indentation
- Spacing around the "as" keyword

### Changed

- Formatter now overwrites formatted files by default instead of outputting to stdout
- Added option to output to stdout when needed
- Version number is now read directly from Cargo.toml at build time

## Release 0.1.0 (2025-08-21)

This is the initial release of the GDScript formatter.

### Added

- Support for many GDScript formatting rules:
  - Consistent spacing between operators, keywords, and after commas in most cases
  - Single and multi-line formatting for arrays and dictionaries
  - Consistent indentation for blocks, function definitions, and control structures
  - Enforces blank lines between functions and classes
- Configuration option for indentation (spaces or tabs)
- Test suite with input/expected file pairs (run with `cargo test`)
- Cross-platform support (Linux, macOS, Windows) and automated builds with GitHub Actions
