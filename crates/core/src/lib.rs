//! `rusty_quack`: a tour of what a Rust extension can register through DuckDB's C API v2.
//!
//! Each module shows one feature of [`duckdb_neo`] and registers it on the
//! [`Extension`] handed to the entrypoint:
//!
//! | Module | Feature | Try it |
//! |---|---|---|
//! | [`scalar`] | scalar function with per-query init state | `SELECT rusty_echo('Jane')` |
//! | [`quack`] | table function with bind data, global and local state | `FROM rusty_quack(['a', 'b'])` |
//! | [`aggregate`] | aggregate function with a full state lifecycle | `SELECT rusty_longest(name) FROM t` |
//! | [`sequence`] | chunked table function with projection and filter pushdown, cardinality and progress | `FROM rusty_sequence(10000) WHERE i < 10` |
//! | [`quack_type`] | custom type and a cast into it | `SELECT 3::QUACK` |
//! | [`options`] | custom setting with validation | `SET quack_emojis = ['🦆']` |
//! | [`copy`] | copy format for `COPY ... TO` and `COPY ... FROM` | `COPY t TO 'ducks.quackfile'` |
//! | [`replacement_scan`] | replacement scans to a table function and to a subquery | `FROM 'ducks.quackfile'`, `FROM quack` |
//! | [`macros`] | table macro | `FROM glaze()` |
//! | [`pragma`] | query pragma with state | `PRAGMA duck_count('🦆🦆')` |
//!
//! The crate is `no_std` + `alloc`; the `std` feature only enables `std` in [`duckdb_neo`],
//! which then reports a panic in a callback as a DuckDB error instead of aborting.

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

use duckdb_neo::{Result, extension::Extension};

pub mod aggregate;
pub mod copy;
pub mod macros;
pub mod options;
pub mod pragma;
pub mod quack;
pub mod quack_type;
pub mod replacement_scan;
pub mod scalar;
pub mod sequence;

/// The category every function of this extension is documented under in `duckdb_functions()`.
pub const CATEGORY: &str = "rusty_quack";

/// Register everything the extension provides.
pub fn register(extension: &Extension) -> Result<()> {
    scalar::register(extension)?;
    quack::register(extension)?;
    aggregate::register(extension)?;
    sequence::register(extension)?;
    quack_type::register(extension)?;
    options::register(extension)?;
    copy::register(extension)?;
    replacement_scan::register(extension)?;
    macros::register(extension)?;
    pragma::register(extension)?;
    Ok(())
}
