# DuckDB Rust extension template
This is an template for Rust based extensions based on the V2 C API of DuckDB. This repository will become a stable basis for pure-Rust DuckDB extensions that can be submitted to the Community extensions repository. 

It contains build pipelines for dynamic and wasm-based extensions. It is prefilled with example functions, so you can have an quick start with duckdb-neo!

Features:
- No DuckDB build required
- No C++ or C code required
- CI/CD chain preconfigured
- (Coming soon) Works with community extensions

## Cloning

Clone the repo with submodules

```shell
git clone --recurse-submodules <repo>
```

## Dependencies
In principle, these extensions can be compiled with the Rust toolchain alone. However, this template relies on some additional
tooling to make life a little easier and to be able to share CI/CD infrastructure with extension templates for other languages:

- Python3
- Python3-venv
- [Make](https://www.gnu.org/software/make)
- Git

Installing these dependencies will vary per platform:
- For Linux, these come generally pre-installed or are available through the distro-specific package manager.
- For MacOS, [homebrew](https://formulae.brew.sh/).
- For Windows, [chocolatey](https://community.chocolatey.org/).

## Project layout

The Cargo workspace contains three crates:

- `crates/core` (`rusty_quack_core`): the shared function implementations and registration.
- `crates/native` (`rusty_quack`): a native `cdylib` with the DuckDB extension entrypoint.
- `crates/wasm` (`rusty_quack_wasm`): a Wasm `staticlib` with the same entrypoint.

Both entrypoint crates depend on `rusty_quack_core`. Each feature lives in its own module under `crates/core/src/`,
and `crates/core/src/lib.rs` registers them; see [What the extension registers](#what-the-extension-registers).
Dependency versions and release settings are shared in the root `Cargo.toml`.

## Building
After installing the dependencies, building is a two-step process. Firstly run:
```shell
make configure
```
This will ensure a Python venv is set up with DuckDB and DuckDB's test runner installed. Additionally, depending on configuration,
DuckDB will be used to determine the correct platform for which you are compiling.

Then, to build the extension run:
```shell
make debug
```
This delegates the build process to cargo, which will produce a shared library in `target/debug/<shared_lib_name>`. After this step,
a script is run to transform the shared library into a loadable extension by appending a binary footer. The resulting extension is written
to the `build/debug` directory.

To create optimized release binaries, simply run `make release` instead.

### Running the extension
To run the extension code, start `duckdb` with `-unsigned` flag. This will allow you to load the local extension file.

```sh
duckdb -unsigned -cmd "LOAD '$PWD/build/debug/extension/rusty_quack/rusty_quack.duckdb_extension';"
```

The extension must be loaded into the exact DuckDB version it was built for (`TARGET_DUCKDB_VERSION` in the Makefile).

### WASM

To build for WASM targets, run `make wasm_eh`. This will create `./build/wasm_eh/release/rusty_quack.duckdb_extension.wasm`, that can then be used inside nodejs or an browser.

### Running the extension (WASM)
In this template there is an helper server that will locally host your extension. Just run
```bash
python3 scripts/host_wasm_target.py
```
Followed by opening https://shell.duckdb.org/?allowUnsignedExtensions=true, and loading the extension in:
```bash
INSTALL AND LOAD 'http://127.0.0.1:8000/rusty_quack.duckdb_extension.wasm';
```

### no-std

You are also able to build your extension as `no-std`. In addition to making your extension more portable, it will also improve the security and binary size of your extension.

There are two caveats however:
- Duckdb-neo still needs `alloc` internally.
- Your extension is not allowed to panic anymore. This will abort the whole duckdb instance. Use `Error` instead.

`core` has no `Mutex`, so the examples that need one (marked _std_ in the table below) are only built with `std`. If you need a lock without `std`, bring your own, e.g. [`spin`](https://docs.rs/spin).

Build and test it with:
```shell
make debug NO_STD=1 # Basically CARGO_PROFILE_DEV_PANIC=abort cargo build -p rusty_quack --no-default-features
make test_debug NO_STD=1 # Skips the tests of the std-only examples
```


### What the extension registers

The template is a small tour of what a Rust extension can register through DuckDB's C API v2. Every function is
documented, so `SELECT * FROM duckdb_functions() WHERE categories = ['rusty_quack']` lists them with descriptions and
examples. The _std_ examples are left out of a `NO_STD=1` build.

| Module (`crates/core/src/`) | Feature of `duckdb-neo` | Try it |
|---|---|---|
| `scalar.rs` | scalar function with per-query init state | `SELECT rusty_echo('Jane')` |
| `quack.rs` _(std)_ | table function with bind data, global and local state | `SELECT * FROM rusty_quack(['Jane', 'Doe'])` |
| `aggregate.rs` | aggregate function: init, update, combine, finalize; order-independent | `SELECT rusty_longest(name) FROM t` |
| `sequence.rs` _(std)_ | chunked table function with projection and filter pushdown, cardinality and progress | `SELECT i FROM rusty_sequence(10000) WHERE i < 10` |
| `quack_type.rs` | custom type and a cast into it, with `CAST` and `TRY_CAST` semantics | `SELECT 3::QUACK, TRY_CAST(11 AS QUACK)` |
| `copy.rs` _(std)_ | copy format for `COPY ... TO` and `COPY ... FROM`, picked from the file extension | `COPY t TO 'ducks.quackfile'` |
| `replacement_scan.rs` | replacement scan: `quack` becomes a subquery | `FROM quack` |
| `quackfile_scan.rs` _(std)_ | replacement scan: a quackfile path becomes a `read_quackfile` call | `SELECT * FROM 'ducks.quackfile'` |
| `options.rs` | custom setting with validation, read by `rusty_quack` at bind time | `SET quack_emojis = ['🦆', '🦀']` |
| `macros.rs` | table macro | `SELECT * FROM glaze()` |
| `pragma.rs` | query pragma with state kept across calls | `PRAGMA duck_count('🦆🦆')` |

```sql
SELECT rusty_echo('Jane');
```

```
┌─────────────────────┐
│ rusty_echo('Jane')  │
│       varchar       │
├─────────────────────┤
│ 🐤 Jane 🦀 Jane     │
└─────────────────────┘
```

```sql
SELECT * FROM rusty_quack(['Jane', 'Doe', 'Loves', 'Ducks']);
```

```
┌─────────┬─────────┬───────────────────────┬─────────────┐
│  name   │  icon   │      concat_name      │ total_index │
│ varchar │ varchar │        varchar        │   uint64    │
├─────────┼─────────┼───────────────────────┼─────────────┤
│ Ducks   │ 🐤      │ Ducks|                │           0 │
│ Loves   │ 🦀      │ Ducks|Loves|          │           1 │
│ Doe     │ 🐥      │ Ducks|Loves|Doe|      │           2 │
│ Jane    │ 🐤      │ Ducks|Loves|Doe|Jane| │           3 │
└─────────┴─────────┴───────────────────────┴─────────────┘
```

`EXPLAIN` shows the optimizer hooks at work. The scan lists only the projected columns, and there is
no `Filter` node: `rusty_sequence` claimed `i < 5` in `pushdown_filter`, so DuckDB dropped its own copy
and the function enforces the filter while scanning.

```sql
EXPLAIN SELECT i FROM rusty_sequence(10000) WHERE i < 5;
```

```
╭─ Rusty Sequence ─────────╮
│ Function: RUSTY_SEQUENCE │
│ Projections: i           │
│ ~10,000 rows             │
╰──────────────────────────╯
```

The `~10,000 rows` is the cardinality that `bind` declared with `set_cardinality`; it is reported before
any filter is pushed down and cannot be revised afterwards, so it stays at the full count even though the
query returns 5 rows. A filter the function does not claim keeps its own node:

```sql
EXPLAIN SELECT i FROM rusty_sequence(10000) WHERE i > 9995;
```

```
╭─ Filter ─────────────────╮
│ Expression: i > 9995     │
│ ~2,000 rows              │
╰─────────────┬────────────╯
╭─ Rusty Sequence ─────────╮
│ Function: RUSTY_SEQUENCE │
│ Projections: i           │
│ ~10,000 rows             │
╰──────────────────────────╯
```

## Testing
This extension uses the DuckDB Python client for testing. This should be automatically installed in the `make configure` step.
The tests themselves are written in the SQLLogicTest format, just like most of DuckDB's tests. A sample test can be found in
`test/sql/<extension_name>.test`. To run the tests using the *debug* build:

```shell
make test_debug
```

or for the *release* build:
```shell
make test_release
```

### Version switching
Testing with different DuckDB versions is really simple:

First, run
```
make clean_all
```
to ensure the previous `make configure` step is deleted.

Then, run
```
DUCKDB_TEST_VERSION=v1.3.2 make configure
```
to select a different duckdb version to test with

Finally, build and test with
```
make debug
make test_debug
```

### Known issues
This is a bit of a footgun, but the extensions produced by this template may (or may not) be broken on windows on python3.11
with the following error on extension load:
```shell
IO Error: Extension '<name>.duckdb_extension' could not be loaded: The specified module could not be found
```
This was resolved by using python 3.12
