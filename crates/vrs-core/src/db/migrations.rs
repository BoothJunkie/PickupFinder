//! Database migration runner

use anyhow::{Context, Result};
use rusqlite::Connection;

const SCHEMA_SQL: &str = include_str!("schema.sql");

/// Run database migrations
pub fn run_migrations(conn: &Connection) -> Result<()> {
    let current_version: i32 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .context("Failed to get schema version")?;

    if current_version == 0 {
        // Initial schema
        conn.execute_batch(SCHEMA_SQL)
            .context("Failed to create initial schema")?;
    }

    Ok(())
}
