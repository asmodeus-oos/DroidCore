//! SQLite database foundation and migrations.

use rusqlite::{Connection, OpenFlags};
use std::path::Path;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum DbError {
    #[error("sqlite error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("io error: {0}")]
    Io(#[from] std::io::Error),
    #[error("migration failed: {0}")]
    Migration(String),
}

pub type DbResult<T> = Result<T, DbError>;

pub struct Database {
    conn: Connection,
}

impl Database {
    /// Open (or create) a database at path with recommended pragmas.
    pub fn open(path: &Path) -> DbResult<Self> {
        let conn = Connection::open_with_flags(
            path,
            OpenFlags::SQLITE_OPEN_READ_WRITE
                | OpenFlags::SQLITE_OPEN_CREATE
                | OpenFlags::SQLITE_OPEN_FULL_MUTEX,
        )?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        conn.execute_batch("PRAGMA journal_mode = WAL;")?;
        conn.busy_timeout(std::time::Duration::from_secs(30))?;
        let db = Self { conn };
        db.ensure_schema_version_table()?;
        Ok(db)
    }

    /// Open an in-memory database (for tests).
    pub fn open_in_memory() -> DbResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        conn.busy_timeout(std::time::Duration::from_secs(30))?;
        let db = Self { conn };
        db.ensure_schema_version_table()?;
        Ok(db)
    }

    fn ensure_schema_version_table(&self) -> DbResult<()> {
        self.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS schema_version (
                version INTEGER PRIMARY KEY,
                applied_at TEXT NOT NULL DEFAULT (datetime('now'))
            );",
        )?;
        Ok(())
    }

    pub fn current_version(&self) -> DbResult<i64> {
        let v: i64 = self
            .conn
            .query_row(
                "SELECT COALESCE(MAX(version), 0) FROM schema_version",
                [],
                |r| r.get(0),
            )
            .unwrap_or(0);
        Ok(v)
    }

    pub fn integrity_check(&self) -> DbResult<bool> {
        let result: String = self
            .conn
            .query_row("PRAGMA integrity_check", [], |r| r.get(0))?;
        Ok(result.eq_ignore_ascii_case("ok"))
    }

    pub fn backup(&self, dest: &Path) -> DbResult<()> {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        self.conn
            .backup(rusqlite::DatabaseName::Main, dest, None)
            .map_err(DbError::Sqlite)?;
        Ok(())
    }

    /// Apply a migration if its version is greater than current.
    pub fn apply_migration(&self, version: i64, sql: &str) -> DbResult<()> {
        let current = self.current_version()?;
        if version <= current {
            return Ok(());
        }
        // Backup before migration.
        let backup_path = std::env::temp_dir().join(format!("droidcore-backup-{}.db", current));
        let _ = self.backup(&backup_path);

        self.conn.execute_batch("BEGIN IMMEDIATE;")?;
        if let Err(err) = self.conn.execute_batch(sql) {
            let _ = self.conn.execute_batch("ROLLBACK;");
            return Err(DbError::Migration(format!(
                "migration {} failed: {:?}",
                version, err
            )));
        }
        self.conn.execute(
            "INSERT INTO schema_version (version) VALUES (?1)",
            rusqlite::params![version],
        )?;
        self.conn.execute_batch("COMMIT;")?;
        Ok(())
    }

    pub fn foreign_keys_enabled(&self) -> DbResult<bool> {
        let v: i64 = self
            .conn
            .query_row("PRAGMA foreign_keys", [], |r| r.get(0))?;
        Ok(v == 1)
    }

    pub fn journal_mode(&self) -> DbResult<String> {
        let v: String = self
            .conn
            .query_row("PRAGMA journal_mode", [], |r| r.get(0))?;
        Ok(v)
    }

    pub fn busy_timeout_ms(&self) -> DbResult<i64> {
        let v: i64 = self
            .conn
            .query_row("PRAGMA busy_timeout", [], |r| r.get(0))?;
        Ok(v)
    }

    pub fn connection(&self) -> &Connection {
        &self.conn
    }
}

/// Corruption recovery guidance.
pub fn corruption_recovery_guidance() -> &'static str {
    "If integrity_check fails: 1) Restore from latest backup. \
     2) Run PRAGMA wal_checkpoint(TRUNCATE). 3) Rebuild database from sync. \
     4) Contact support with diagnostics."
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_in_memory() {
        let db = Database::open_in_memory().unwrap();
        assert!(db.integrity_check().unwrap());
        assert!(db.foreign_keys_enabled().unwrap());
    }

    #[test]
    fn migration_applies() {
        let db = Database::open_in_memory().unwrap();
        db.apply_migration(1, "CREATE TABLE t (id INTEGER PRIMARY KEY);")
            .unwrap();
        assert_eq!(db.current_version().unwrap(), 1);
        // idempotent
        db.apply_migration(1, "CREATE TABLE t (id INTEGER PRIMARY KEY);")
            .unwrap();
        assert_eq!(db.current_version().unwrap(), 1);
    }

    #[test]
    fn migration_rollback_on_failure() {
        let db = Database::open_in_memory().unwrap();
        db.apply_migration(1, "CREATE TABLE t (id INTEGER PRIMARY KEY);")
            .unwrap();
        let res = db.apply_migration(2, "CREATE TABLE bad (x); INSERT INTO nope VALUES (1);");
        assert!(res.is_err());
        assert_eq!(db.current_version().unwrap(), 1);
    }

    #[test]
    fn busy_timeout_set() {
        let db = Database::open_in_memory().unwrap();
        assert!(db.busy_timeout_ms().unwrap() > 0);
    }
}
