CREATE TABLE IF NOT EXISTS devices (
    id TEXT PRIMARY KEY,
    serial TEXT NOT NULL,
    model TEXT,
    manufacturer TEXT,
    android_version TEXT,
    sdk_level INTEGER,
    connection_state TEXT NOT NULL DEFAULT 'disconnected',
    transport TEXT,
    access_mode TEXT NOT NULL DEFAULT 'standard',
    last_seen_ms INTEGER,
    created_at_ms INTEGER NOT NULL DEFAULT 0,
    updated_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS device_observations (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    source TEXT NOT NULL,
    collected_at_ms INTEGER NOT NULL,
    key TEXT NOT NULL,
    value TEXT,
    provenance TEXT
);

CREATE TABLE IF NOT EXISTS applications (
    id TEXT PRIMARY KEY,
    device_id TEXT NOT NULL REFERENCES devices(id) ON DELETE CASCADE,
    package_name TEXT NOT NULL,
    user_id TEXT,
    version_name TEXT,
    version_code INTEGER,
    is_system INTEGER NOT NULL DEFAULT 0,
    enabled INTEGER NOT NULL DEFAULT 1,
    installed_at_ms INTEGER,
    updated_at_ms INTEGER,
    UNIQUE(device_id, package_name, user_id)
);

CREATE TABLE IF NOT EXISTS application_components (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    application_id TEXT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    component_name TEXT NOT NULL,
    component_type TEXT,
    enabled INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS application_permissions (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    application_id TEXT NOT NULL REFERENCES applications(id) ON DELETE CASCADE,
    permission_name TEXT NOT NULL,
    granted INTEGER NOT NULL DEFAULT 0,
    flags TEXT
);

CREATE TABLE IF NOT EXISTS package_profiles (
    package_name TEXT PRIMARY KEY,
    display_name TEXT,
    category TEXT,
    description TEXT,
    known_safe INTEGER NOT NULL DEFAULT 0,
    updated_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS package_evidence (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    package_name TEXT NOT NULL REFERENCES package_profiles(package_name) ON DELETE CASCADE,
    evidence_type TEXT,
    source TEXT,
    collected_at_ms INTEGER,
    detail TEXT
);

CREATE TABLE IF NOT EXISTS operations (
    id TEXT PRIMARY KEY,
    device_id TEXT REFERENCES devices(id) ON DELETE SET NULL,
    kind TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    reversibility TEXT NOT NULL DEFAULT 'unknown',
    started_at_ms INTEGER,
    finished_at_ms INTEGER,
    error TEXT,
    metadata_json TEXT
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    name TEXT,
    status TEXT NOT NULL DEFAULT 'pending',
    created_at_ms INTEGER,
    scheduled_at_ms INTEGER,
    started_at_ms INTEGER,
    finished_at_ms INTEGER,
    payload_json TEXT
);

CREATE TABLE IF NOT EXISTS presets (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL,
    description TEXT,
    created_at_ms INTEGER,
    updated_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS preset_items (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    preset_id TEXT NOT NULL REFERENCES presets(id) ON DELETE CASCADE,
    item_type TEXT,
    item_value TEXT,
    position INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS agent_sessions (
    id TEXT PRIMARY KEY,
    device_id TEXT REFERENCES devices(id) ON DELETE SET NULL,
    started_at_ms INTEGER,
    ended_at_ms INTEGER,
    capabilities_json TEXT
);

CREATE TABLE IF NOT EXISTS agent_capabilities (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    session_id TEXT NOT NULL REFERENCES agent_sessions(id) ON DELETE CASCADE,
    capability TEXT NOT NULL,
    granted INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS workflows (
    id TEXT PRIMARY KEY,
    name TEXT,
    description TEXT,
    definition_json TEXT,
    created_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS workflow_runs (
    id TEXT PRIMARY KEY,
    workflow_id TEXT NOT NULL REFERENCES workflows(id) ON DELETE CASCADE,
    device_id TEXT REFERENCES devices(id) ON DELETE SET NULL,
    status TEXT NOT NULL DEFAULT 'pending',
    started_at_ms INTEGER,
    finished_at_ms INTEGER,
    result_json TEXT
);

CREATE TABLE IF NOT EXISTS file_transfers (
    id TEXT PRIMARY KEY,
    device_id TEXT REFERENCES devices(id) ON DELETE SET NULL,
    direction TEXT NOT NULL,
    local_path TEXT,
    remote_path TEXT,
    size_bytes INTEGER,
    status TEXT NOT NULL DEFAULT 'pending',
    started_at_ms INTEGER,
    finished_at_ms INTEGER,
    error TEXT
);

CREATE TABLE IF NOT EXISTS apk_library_items (
    id TEXT PRIMARY KEY,
    file_name TEXT,
    sha256 TEXT,
    size_bytes INTEGER,
    package_name TEXT,
    version_name TEXT,
    version_code INTEGER,
    added_at_ms INTEGER,
    path TEXT
);

CREATE TABLE IF NOT EXISTS diagnostic_reports (
    id TEXT PRIMARY KEY,
    device_id TEXT REFERENCES devices(id) ON DELETE SET NULL,
    created_at_ms INTEGER,
    kind TEXT,
    summary TEXT,
    content TEXT,
    path TEXT
);

CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value TEXT,
    updated_at_ms INTEGER
);

CREATE TABLE IF NOT EXISTS schema_migrations (
    version INTEGER PRIMARY KEY,
    name TEXT,
    applied_at TEXT NOT NULL DEFAULT (datetime('now'))
);
