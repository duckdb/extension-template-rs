//! `rusty_quack`: a tour of what a Rust extension can register through DuckDB's C API v2.
//!
//! Each module shows one feature of [`duckdb_neo`] and registers it on the
//! [`Extension`] handed to the entrypoint. Modules marked _std_ need a `Mutex`
//! and are only built with the `std` feature:
//!
//! | Module | Feature | Try it |
//! |---|---|---|
//! | [`scalar`] | scalar function with per-query init state | `SELECT rusty_echo('Jane')` |
//! | `quack` _(std)_ | table function with bind data, global and local state | `FROM rusty_quack(['a', 'b'])` |
//! | [`aggregate`] | aggregate function with a full state lifecycle | `SELECT rusty_longest(name) FROM t` |
//! | `sequence` _(std)_ | chunked table function with projection and filter pushdown, cardinality and progress | `FROM rusty_sequence(10000) WHERE i < 10` |
//! | [`quack_type`] | custom type and a cast into it | `SELECT 3::QUACK` |
//! | [`options`] | custom setting with validation | `SET quack_emojis = ['🦆']` |
//! | `copy` _(std)_ | copy format for `COPY ... TO` and `COPY ... FROM` | `COPY t TO 'ducks.quackfile'` |
//! | [`replacement_scan`] | replacement scan to a subquery | `FROM quack` |
//! | `quackfile_scan` _(std)_ | replacement scan to a table function | `FROM 'ducks.quackfile'` |
//! | [`macros`] | table macro | `FROM glaze()` |
//! | [`pragma`] | query pragma with state | `PRAGMA duck_count('🦆🦆')` |
//!
//! The crate is `no_std` + `alloc`. The `std` feature adds the _std_ modules and makes
//! [`duckdb_neo`] report a panic in a callback as a DuckDB error instead of aborting.

#![cfg_attr(not(test), no_std)]
// Without `std` a panic aborts the whole DuckDB process, so flag code that can panic.
#![cfg_attr(
    not(feature = "std"),
    warn(
        clippy::expect_used,
        clippy::indexing_slicing,
        clippy::panic,
        clippy::todo,
        clippy::unimplemented,
        clippy::unwrap_used
    )
)]

extern crate alloc;
#[cfg(feature = "std")]
extern crate std;

use duckdb_neo::{Result, extension::Extension};

pub mod aggregate;
// The `std` modules need a `Mutex`; see `register`.
#[cfg(feature = "std")]
pub mod copy;
pub mod macros;
pub mod options;
pub mod pragma;
#[cfg(feature = "std")]
pub mod quack;
pub mod quack_type;
#[cfg(feature = "std")]
pub mod quackfile_scan;
pub mod replacement_scan;
pub mod scalar;
#[cfg(feature = "std")]
pub mod sequence;

/// The category every function of this extension is documented under in `duckdb_functions()`.
pub const CATEGORY: &str = "rusty_quack";

/// Register everything the extension provides.
pub fn register(extension: &Extension) -> Result<()> {
    scalar::register(extension)?;
    aggregate::register(extension)?;
    quack_type::register(extension)?;
    options::register(extension)?;
    replacement_scan::register(extension)?;
    macros::register(extension)?;
    pragma::register(extension)?;

    // These share mutable state between DuckDB's worker threads through a `Mutex`,
    // which `core` lacks. Without `std`, bring a lock of your own to enable them.
    #[cfg(feature = "std")]
    {
        // `exec` pops names from the shared bind data.
        quack::register(extension)?;
        // `pushdown_filter` records the accepted limit for `exec`.
        sequence::register(extension)?;
        // The output file is written by `flush` and the input file read by `exec`.
        copy::register(extension)?;
        // Reads the same file as `copy`, so it needs the same lock.
        quackfile_scan::register(extension)?;
    }
    Ok(())
}
