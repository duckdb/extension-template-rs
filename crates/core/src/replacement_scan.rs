//! A replacement scan: `SELECT * FROM quack`.
//!
//! DuckDB consults [`ReplacementScanCallbacks::scan`] while binding, for every
//! table name the catalog cannot resolve. A quoted path counts as a name. A
//! scan claims the names it wants and leaves the rest for the next scan, or the
//! usual "table does not exist" error.
//!
//! Here the name `quack` becomes the subquery [`QUACK_QUERY`]; a real table
//! named `quack` still wins, since the catalog is checked first. With `std`,
//! `quackfile_scan` registers a second scan that turns a path into a table
//! function call.

use duckdb_neo::{
    Result,
    connection::Context,
    extension::Extension,
    qualified_name::QualifiedName,
    replacement_scan::{
        ReplacementHandle, ReplacementScanBuilder, ReplacementScanCallbacks, ReplacementType,
    },
};

/// What `FROM quack` reads instead.
pub const QUACK_QUERY: &str = "SELECT 'quack' AS quack";

struct QuackScan;

impl ReplacementScanCallbacks for QuackScan {
    fn scan(
        &self,
        _context: &Context,
        name: &QualifiedName,
        handle: ReplacementHandle<'_>,
    ) -> Result<()> {
        let name = name.get_view()?;
        if name.catalog.is_none()
            && name.schema.is_none()
            && name.table.eq_ignore_ascii_case("quack")
        {
            handle.set_reference(ReplacementType::Subquery(QUACK_QUERY.into()))?;
        }
        Ok(())
    }
}

pub(crate) fn register(extension: &Extension) -> Result<()> {
    ReplacementScanBuilder::new(QuackScan).register(extension)
}
