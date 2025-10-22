//! Database module

mod migrations;

use anyhow::{Context, Result};
use rusqlite::Connection;
use std::path::Path;

pub use migrations::run_migrations;

/// Database handle
pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open or create database at path
    pub fn new<P: AsRef<Path>>(path: P) -> Result<Self> {
        let conn = Connection::open(path.as_ref())
            .context("Failed to open database")?;

        // Run migrations
        run_migrations(&conn)?;

        Ok(Self { conn })
    }

    /// Get database connection
    pub fn conn(&self) -> &Connection {
        &self.conn
    }

    /// List all tables in database
    pub fn list_tables(&self) -> Result<Vec<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT name FROM sqlite_master WHERE type='table' ORDER BY name"
        )?;

        let tables = stmt
            .query_map([], |row| row.get(0))?
            .collect::<Result<Vec<String>, _>>()?;

        Ok(tables)
    }

    /// Get schema version
    pub fn schema_version(&self) -> Result<i32> {
        let version: i32 = self.conn.pragma_query_value(None, "user_version", |row| row.get(0))?;
        Ok(version)
    }
}
