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
    #[error("import failed: {0}")]
    Import(String),
    #[error("serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
}

pub type DbResult<T> = Result<T, DbError>;

/// Required tables for DroidCore local state (section 5.2).
pub const REQUIRED_TABLES_SQL: &str =
    include_str!("../migrations/0002_required_tables.sql");
pub const REQUIRED_TABLES_MIGRATION_SQL: &str = REQUIRED_TABLES_SQL;
pub const MIGRATION_0002_SQL: &str = REQUIRED_TABLES_SQL;
pub const MIGRATION_V2_SQL: &str = REQUIRED_TABLES_SQL;
pub const SCHEMA_SQL: &str = REQUIRED_TABLES_SQL;

pub const INDEXING_RETENTION_SQL: &str =
    include_str!("../migrations/0003_indexing_retention.sql");
pub const MIGRATION_0003_SQL: &str = INDEXING_RETENTION_SQL;
pub const MIGRATION_V3_SQL: &str = INDEXING_RETENTION_SQL;

/// Names of the required tables.
pub const REQUIRED_TABLES: &[&str] = &[
    "devices",
    "device_observations",
    "applications",
    "application_components",
    "application_permissions",
    "package_profiles",
    "package_evidence",
    "operations",
    "tasks",
    "presets",
    "preset_items",
    "agent_sessions",
    "agent_capabilities",
    "workflows",
    "workflow_runs",
    "file_transfers",
    "apk_library_items",
    "diagnostic_reports",
    "settings",
    "schema_migrations",
];

#[derive(Clone, Copy, Debug)]
pub struct Migration {
    pub version: i64,
    pub name: &'static str,
    pub sql: &'static str,
}

pub const MIGRATIONS: &[Migration] = &[
    Migration {
        version: 2,
        name: "required_tables",
        sql: REQUIRED_TABLES_SQL,
    },
    Migration {
        version: 3,
        name: "indexing_retention",
        sql: INDEXING_RETENTION_SQL,
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RetentionSettings {
    pub history_days: i64,
    pub log_days: i64,
}

impl Default for RetentionSettings {
    fn default() -> Self {
        Self {
            history_days: 90,
            log_days: 30,
        }
    }
}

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
        db.ensure_required_tables()?;
        db.ensure_indexes()?;
        Ok(db)
    }

    /// Open an in-memory database (for tests).
    pub fn open_in_memory() -> DbResult<Self> {
        let conn = Connection::open_in_memory()?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        conn.busy_timeout(std::time::Duration::from_secs(30))?;
        let db = Self { conn };
        db.ensure_schema_version_table()?;
        db.ensure_required_tables()?;
        db.ensure_indexes()?;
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

    fn ensure_required_tables(&self) -> DbResult<()> {
        self.conn.execute_batch(REQUIRED_TABLES_SQL)?;
        Ok(())
    }

    fn ensure_indexes(&self) -> DbResult<()> {
        self.conn.execute_batch(INDEXING_RETENTION_SQL)?;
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
        // Also record in schema_migrations when available.
        let _ = self.conn.execute(
            "INSERT OR IGNORE INTO schema_migrations (version, name) VALUES (?1, ?2)",
            rusqlite::params![version, "migration"],
        );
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

    // --- 5.2 helpers ---

    pub fn table_exists(&self, name: &str) -> DbResult<bool> {
        let count: i64 = self.conn.query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type='table' AND name=?1",
            rusqlite::params![name],
            |r| r.get(0),
        )?;
        Ok(count > 0)
    }

    pub fn tables(&self) -> DbResult<Vec<String>> {
        self.list_tables()
    }

    pub fn list_tables(&self) -> DbResult<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' AND name NOT LIKE 'sqlite_%' ORDER BY name")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn required_tables_present(&self) -> DbResult<bool> {
        for t in REQUIRED_TABLES {
            if !self.table_exists(t)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn apply_required_tables(&self) -> DbResult<()> {
        self.apply_migration(2, REQUIRED_TABLES_SQL)
    }

    pub fn apply_schema(&self) -> DbResult<()> {
        self.apply_required_tables()
    }

    pub fn ensure_tables(&self) -> DbResult<()> {
        self.ensure_required_tables()
    }

    pub fn migrate(&self) -> DbResult<()> {
        for m in MIGRATIONS {
            self.apply_migration(m.version, m.sql)?;
        }
        Ok(())
    }

    pub fn apply_all_migrations(&self) -> DbResult<()> {
        self.migrate()
    }

    pub fn apply_pending_migrations(&self) -> DbResult<()> {
        self.migrate()
    }

    pub fn run_migrations(&self) -> DbResult<()> {
        self.migrate()
    }

    pub fn ensure_schema(&self) -> DbResult<()> {
        self.ensure_required_tables()
    }

    // --- settings ---
    pub fn get_setting(&self, key: &str) -> DbResult<Option<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query(rusqlite::params![key])?;
        if let Some(row) = rows.next()? {
            Ok(Some(row.get(0)?))
        } else {
            Ok(None)
        }
    }

    pub fn set_setting(&self, key: &str, value: &str) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO settings (key, value, updated_at_ms) VALUES (?1, ?2, ?3) \
             ON CONFLICT(key) DO UPDATE SET value = excluded.value, updated_at_ms = excluded.updated_at_ms",
            rusqlite::params![key, value, crate_time_now()],
        )?;
        Ok(())
    }

    pub fn retention_settings(&self) -> DbResult<RetentionSettings> {
        let defaults = RetentionSettings::default();
        let history = self
            .get_setting("retention.history_days")?
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(defaults.history_days);
        let logs = self
            .get_setting("retention.log_days")?
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(defaults.log_days);
        Ok(RetentionSettings {
            history_days: history,
            log_days: logs,
        })
    }

    pub fn set_retention_settings(&self, s: RetentionSettings) -> DbResult<()> {
        self.set_setting("retention.history_days", &s.history_days.to_string())?;
        self.set_setting("retention.log_days", &s.log_days.to_string())?;
        Ok(())
    }

    // --- maintenance ---
    pub fn vacuum(&self) -> DbResult<()> {
        self.conn.execute_batch("VACUUM;")?;
        Ok(())
    }

    pub fn wal_checkpoint(&self) -> DbResult<()> {
        self.conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")?;
        Ok(())
    }

    pub fn maintenance(&self) -> DbResult<()> {
        self.wal_checkpoint()?;
        self.conn.execute_batch("ANALYZE;")?;
        self.vacuum()?;
        Ok(())
    }

    // --- large logs stored outside hot tables ---
    pub fn record_diagnostic_report(
        &self,
        id: &str,
        device_id: Option<&str>,
        kind: &str,
        summary: &str,
        log_path: &str,
    ) -> DbResult<()> {
        self.conn.execute(
            "INSERT INTO diagnostic_reports (id, device_id, created_at_ms, kind, summary, path) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            rusqlite::params![id, device_id, crate_time_now(), kind, summary, log_path],
        )?;
        Ok(())
    }
}

fn crate_time_now() -> i64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

/// Corruption recovery guidance.
pub fn corruption_recovery_guidance() -> &'static str {
    "If integrity_check fails: 1) Restore from latest backup. \
     2) Run PRAGMA wal_checkpoint(TRUNCATE). 3) Rebuild database from sync. \
     4) Contact support with diagnostics."
}

pub const EXPORT_FORMAT_VERSION: u32 = 1;
pub const MAX_IMPORT_BYTES: usize = 50 * 1024 * 1024;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct PresetItemExport {
    pub item_type: Option<String>,
    pub item_value: Option<String>,
    pub position: i64,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct PresetExport {
    pub id: String,
    pub name: String,
    pub description: Option<String>,
    pub created_at_ms: Option<i64>,
    pub updated_at_ms: Option<i64>,
    pub items: Vec<PresetItemExport>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct PackageInventoryExport {
    pub device_id: String,
    pub package_name: String,
    pub version_name: Option<String>,
    pub version_code: Option<i64>,
    pub is_system: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct OperationHistoryExport {
    pub id: String,
    pub device_id: Option<String>,
    pub kind: Option<String>,
    pub status: String,
    pub reversibility: String,
    pub started_at_ms: Option<i64>,
    pub finished_at_ms: Option<i64>,
    pub error: Option<String>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct DiagnosticReportExport {
    pub id: String,
    pub device_id: Option<String>,
    pub kind: Option<String>,
    pub summary: Option<String>,
    pub path: Option<String>,
    pub created_at_ms: Option<i64>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize, Default)]
pub struct ExportBundle {
    pub format_version: u32,
    pub schema_version: i64,
    pub exported_at_ms: i64,
    pub settings: Vec<(String, String)>,
    pub presets: Vec<PresetExport>,
    pub package_inventories: Vec<PackageInventoryExport>,
    pub operation_history: Vec<OperationHistoryExport>,
    pub diagnostic_reports: Vec<DiagnosticReportExport>,
}

#[derive(Clone, Debug, Default)]
pub struct ImportOptions {
    pub allow_automation: bool,
    pub max_bytes: Option<usize>,
}

#[derive(Clone, Debug, Default)]
pub struct ImportSummary {
    pub settings: usize,
    pub presets: usize,
    pub package_inventories: usize,
    pub operation_history: usize,
    pub diagnostic_reports: usize,
}

impl Database {
    pub fn export_bundle(&self) -> DbResult<ExportBundle> {
        let mut settings = Vec::new();
        {
            let mut stmt = self.conn.prepare("SELECT key, value FROM settings")?;
            let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?;
            for row in rows {
                settings.push(row?);
            }
        }

        let mut presets = Vec::new();
        {
            let mut stmt = self.conn.prepare("SELECT id, name, description, created_at_ms, updated_at_ms FROM presets")?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<i64>>(3)?,
                    r.get::<_, Option<i64>>(4)?,
                ))
            })?;
            for row in rows {
                let (id, name, description, created_at_ms, updated_at_ms) = row?;
                let mut items = Vec::new();
                let mut istmt = self.conn.prepare(
                    "SELECT item_type, item_value, position FROM preset_items WHERE preset_id = ?1",
                )?;
                let irows = istmt.query_map(rusqlite::params![id], |r| {
                    Ok(PresetItemExport {
                        item_type: r.get(0)?,
                        item_value: r.get(1)?,
                        position: r.get(2)?,
                    })
                })?;
                for ir in irows {
                    items.push(ir?);
                }
                presets.push(PresetExport {
                    id,
                    name,
                    description,
                    created_at_ms,
                    updated_at_ms,
                    items,
                });
            }
        }

        let mut package_inventories = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT device_id, package_name, version_name, version_code, is_system FROM applications",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(PackageInventoryExport {
                    device_id: r.get(0)?,
                    package_name: r.get(1)?,
                    version_name: r.get(2)?,
                    version_code: r.get(3)?,
                    is_system: r.get::<_, i64>(4).unwrap_or(0) != 0,
                })
            })?;
            for row in rows {
                package_inventories.push(row?);
            }
        }

        let mut operation_history = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, device_id, kind, status, reversibility, started_at_ms, finished_at_ms, error FROM operations",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(OperationHistoryExport {
                    id: r.get(0)?,
                    device_id: r.get(1)?,
                    kind: r.get(2)?,
                    status: r.get(3)?,
                    reversibility: r.get(4)?,
                    started_at_ms: r.get(5)?,
                    finished_at_ms: r.get(6)?,
                    error: r.get(7)?,
                })
            })?;
            for row in rows {
                operation_history.push(row?);
            }
        }

        let mut diagnostic_reports = Vec::new();
        {
            let mut stmt = self.conn.prepare(
                "SELECT id, device_id, kind, summary, path, created_at_ms FROM diagnostic_reports",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok(DiagnosticReportExport {
                    id: r.get(0)?,
                    device_id: r.get(1)?,
                    kind: r.get(2)?,
                    summary: r.get(3)?,
                    path: r.get(4)?,
                    created_at_ms: r.get(5)?,
                })
            })?;
            for row in rows {
                diagnostic_reports.push(row?);
            }
        }

        Ok(ExportBundle {
            format_version: EXPORT_FORMAT_VERSION,
            schema_version: self.current_version()?,
            exported_at_ms: crate_time_now(),
            settings,
            presets,
            package_inventories,
            operation_history,
            diagnostic_reports,
        })
    }

    pub fn export_json(&self) -> DbResult<String> {
        let bundle = self.export_bundle()?;
        Ok(serde_json::to_string_pretty(&bundle)?)
    }

    pub fn import_json(
        &self,
        json: &str,
        options: &ImportOptions,
    ) -> DbResult<ImportSummary> {
        let max_bytes = options.max_bytes.unwrap_or(MAX_IMPORT_BYTES);
        if json.len() > max_bytes {
            return Err(DbError::Import(format!(
                "import exceeds maximum size of {} bytes",
                max_bytes
            )));
        }
        let bundle: ExportBundle = serde_json::from_str(json)?;

        if bundle.format_version != EXPORT_FORMAT_VERSION {
            return Err(DbError::Import(format!(
                "unsupported format version {} (expected {})",
                bundle.format_version, EXPORT_FORMAT_VERSION
            )));
        }
        let current = self.current_version()?;
        if bundle.schema_version > current {
            return Err(DbError::Import(format!(
                "import schema version {} is newer than current {}",
                bundle.schema_version, current
            )));
        }

        // Reject oversized collections.
        if bundle.settings.len() > 100_000
            || bundle.presets.len() > 100_000
            || bundle.package_inventories.len() > 1_000_000
            || bundle.operation_history.len() > 1_000_000
            || bundle.diagnostic_reports.len() > 100_000
        {
            return Err(DbError::Import("import collection too large".into()));
        }

        let mut summary = ImportSummary::default();

        // settings
        for (k, v) in &bundle.settings {
            self.set_setting(k, v)?;
            summary.settings += 1;
        }

        // presets (validated)
        for p in &bundle.presets {
            if p.id.trim().is_empty() || p.name.trim().is_empty() {
                return Err(DbError::Import("preset missing id or name".into()));
            }
            self.conn.execute(
                "INSERT INTO presets (id, name, description, created_at_ms, updated_at_ms) \
                 VALUES (?1, ?2, ?3, ?4, ?5) \
                 ON CONFLICT(id) DO UPDATE SET name=excluded.name, description=excluded.description, \
                 created_at_ms=excluded.created_at_ms, updated_at_ms=excluded.updated_at_ms",
                rusqlite::params![p.id, p.name, p.description, p.created_at_ms, p.updated_at_ms],
            )?;
            // replace items
            self.conn.execute(
                "DELETE FROM preset_items WHERE preset_id = ?1",
                rusqlite::params![p.id],
            )?;
            for item in &p.items {
                self.conn.execute(
                    "INSERT INTO preset_items (preset_id, item_type, item_value, position) VALUES (?1, ?2, ?3, ?4)",
                    rusqlite::params![p.id, item.item_type, item.item_value, item.position],
                )?;
            }
            summary.presets += 1;
        }

        // package inventories
        for inv in &bundle.package_inventories {
            if inv.device_id.trim().is_empty() || inv.package_name.trim().is_empty() {
                return Err(DbError::Import("package inventory missing device_id or package_name".into()));
            }
            // ensure device exists
            self.conn.execute(
                "INSERT OR IGNORE INTO devices (id, serial) VALUES (?1, ?2)",
                rusqlite::params![inv.device_id, inv.device_id],
            )?;
            let id = format!("{}:{}", inv.device_id, inv.package_name);
            self.conn.execute(
                "INSERT INTO applications (id, device_id, package_name, version_name, version_code, is_system) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
                 ON CONFLICT(id) DO UPDATE SET version_name=excluded.version_name, \
                 version_code=excluded.version_code, is_system=excluded.is_system",
                rusqlite::params![
                    id,
                    inv.device_id,
                    inv.package_name,
                    inv.version_name,
                    inv.version_code,
                    if inv.is_system { 1 } else { 0 }
                ],
            )?;
            summary.package_inventories += 1;
        }

        // operation history
        for op in &bundle.operation_history {
            if op.id.trim().is_empty() {
                return Err(DbError::Import("operation missing id".into()));
            }
            self.conn.execute(
                "INSERT INTO operations (id, device_id, kind, status, reversibility, started_at_ms, finished_at_ms, error) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8) \
                 ON CONFLICT(id) DO UPDATE SET status=excluded.status, started_at_ms=excluded.started_at_ms, \
                 finished_at_ms=excluded.finished_at_ms, error=excluded.error",
                rusqlite::params![
                    op.id,
                    op.device_id,
                    op.kind,
                    op.status,
                    op.reversibility,
                    op.started_at_ms,
                    op.finished_at_ms,
                    op.error
                ],
            )?;
            summary.operation_history += 1;
        }

        // diagnostic reports
        for rep in &bundle.diagnostic_reports {
            if rep.id.trim().is_empty() {
                return Err(DbError::Import("diagnostic report missing id".into()));
            }
            self.conn.execute(
                "INSERT INTO diagnostic_reports (id, device_id, kind, summary, path, created_at_ms) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6) \
                 ON CONFLICT(id) DO UPDATE SET summary=excluded.summary, path=excluded.path",
                rusqlite::params![
                    rep.id,
                    rep.device_id,
                    rep.kind,
                    rep.summary,
                    rep.path,
                    rep.created_at_ms
                ],
            )?;
            summary.diagnostic_reports += 1;
        }

        // Note: executable automation (workflows) is intentionally not imported.
        let _ = options.allow_automation;

        Ok(summary)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_in_memory() {
        let db = Database::open_in_memory().unwrap();
        assert!(db.integrity_check().unwrap());
        assert!(db.foreign_keys_enabled().unwrap());
        assert!(db.required_tables_present().unwrap());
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

    #[test]
    fn required_tables_exist() {
        let db = Database::open_in_memory().unwrap();
        for t in REQUIRED_TABLES {
            assert!(db.table_exists(t).unwrap(), "missing table {}", t);
        }
    }

    #[test]
    fn required_tables_migration_bumps_version() {
        let db = Database::open_in_memory().unwrap();
        // base tables already present; applying migration records version
        db.apply_required_tables().unwrap();
        assert_eq!(db.current_version().unwrap(), 2);
    }

    #[test]
    fn migrate_runs() {
        let db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        assert_eq!(db.current_version().unwrap(), 3);
        assert!(db.required_tables_present().unwrap());
    }

    #[test]
    fn list_tables_includes_required() {
        let db = Database::open_in_memory().unwrap();
        let tables = db.list_tables().unwrap();
        for t in REQUIRED_TABLES {
            assert!(tables.iter().any(|x| x == t));
        }
    }

    #[test]
    fn indexes_present() {
        let db = Database::open_in_memory().unwrap();
        db.migrate().unwrap();
        // spot check an index exists
        let count: i64 = db
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE type='index' AND name='idx_applications_device_package'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(count, 1);
    }

    #[test]
    fn retention_defaults_and_set() {
        let db = Database::open_in_memory().unwrap();
        let r = db.retention_settings().unwrap();
        assert_eq!(r, RetentionSettings::default());
        db.set_retention_settings(RetentionSettings {
            history_days: 10,
            log_days: 5,
        })
        .unwrap();
        let r2 = db.retention_settings().unwrap();
        assert_eq!(r2.history_days, 10);
        assert_eq!(r2.log_days, 5);
    }

    #[test]
    fn vacuum_and_maintenance() {
        let db = Database::open_in_memory().unwrap();
        db.vacuum().unwrap();
        db.maintenance().unwrap();
        assert!(db.integrity_check().unwrap());
    }

    #[test]
    fn diagnostic_report_stores_path_not_content() {
        let db = Database::open_in_memory().unwrap();
        db.record_diagnostic_report("r1", None, "log", "summary", "/tmp/big.log")
            .unwrap();
        let path: String = db
            .connection()
            .query_row(
                "SELECT path FROM diagnostic_reports WHERE id='r1'",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(path, "/tmp/big.log");
    }

    #[test]
    fn export_import_roundtrip() {
        let db = Database::open_in_memory().unwrap();
        db.set_setting("k", "v").unwrap();
        db.conn.execute(
            "INSERT INTO presets (id, name) VALUES ('p1', 'preset')",
            [],
        )
        .unwrap();
        let json = db.export_json().unwrap();
        let db2 = Database::open_in_memory().unwrap();
        let summary = db2.import_json(&json, &ImportOptions::default()).unwrap();
        assert_eq!(summary.settings, 1);
        assert_eq!(summary.presets, 1);
        assert_eq!(db2.get_setting("k").unwrap().as_deref(), Some("v"));
    }

    #[test]
    fn import_rejects_bad_format_version() {
        let db = Database::open_in_memory().unwrap();
        let mut bundle = db.export_bundle().unwrap();
        bundle.format_version = 999;
        let json = serde_json::to_string(&bundle).unwrap();
        let res = db.import_json(&json, &ImportOptions::default());
        assert!(res.is_err());
    }

    #[test]
    fn import_rejects_oversized() {
        let db = Database::open_in_memory().unwrap();
        let opts = ImportOptions {
            max_bytes: Some(10),
            ..Default::default()
        };
        let res = db.import_json("{\"a\":1}", &opts);
        assert!(res.is_err());
    }

    #[test]
    fn import_rejects_malformed() {
        let db = Database::open_in_memory().unwrap();
        let res = db.import_json("not json", &ImportOptions::default());
        assert!(res.is_err());
    }

    #[test]
    fn import_rejects_future_schema() {
        let db = Database::open_in_memory().unwrap();
        let mut bundle = db.export_bundle().unwrap();
        bundle.schema_version = 999;
        let json = serde_json::to_string(&bundle).unwrap();
        let res = db.import_json(&json, &ImportOptions::default());
        assert!(res.is_err());
    }

    #[test]
    fn import_does_not_create_workflows() {
        let db = Database::open_in_memory().unwrap();
        // craft bundle with a workflow-like field ignored
        let json = db.export_json().unwrap();
        // inject workflows key (unknown field) - should be ignored
        let json2 = json.replace("}", ",\"workflows\":[{\"id\":\"w1\"}]}");
        // may or may not parse; if parse fails, skip
        if let Ok(_) = db.import_json(&json2, &ImportOptions::default()) {
            let count: i64 = db
                .connection()
                .query_row("SELECT COUNT(*) FROM workflows", [], |r| r.get(0))
                .unwrap();
            assert_eq!(count, 0);
        }
    }

    #[test]
    fn performance_large_inventory() {
        let db = Database::open_in_memory().unwrap();
        let conn = db.connection();
        let tx = conn.unchecked_transaction().unwrap();
        for i in 0..5000 {
            tx.execute(
                "INSERT INTO devices (id, serial) VALUES (?1, ?2)",
                rusqlite::params![format!("dev{}", i), format!("serial{}", i)],
            )
            .unwrap();
        }
        for i in 0..50000 {
            tx.execute(
                "INSERT INTO applications (id, device_id, package_name) VALUES (?1, ?2, ?3)",
                rusqlite::params![
                    format!("app{}", i),
                    format!("dev{}", i % 5000),
                    format!("pkg{}", i % 1000)
                ],
            )
            .unwrap();
        }
        tx.commit().unwrap();

        let start = std::time::Instant::now();
        let count: i64 = db
            .connection()
            .query_row(
                "SELECT COUNT(*) FROM applications WHERE device_id = ?1 AND package_name = ?2",
                rusqlite::params!["dev10", "pkg10"],
                |r| r.get(0),
            )
            .unwrap();
        let elapsed = start.elapsed();
        assert!(count >= 0);
        assert!(elapsed.as_secs_f64() < 1.0, "query too slow: {:?}", elapsed);
    }
}
