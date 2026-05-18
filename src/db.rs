use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::{Connection, Result, params};

use crate::models::*;

pub type Db = Arc<Mutex<Connection>>;

pub fn open(path: &Path) -> Result<Db> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).ok();
    }
    let conn = Connection::open(path)?;
    Ok(Arc::new(Mutex::new(conn)))
}

pub fn migrate(db: &Db) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute_batch("
        CREATE TABLE IF NOT EXISTS connections (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            name       TEXT    NOT NULL,
            grp        TEXT    NOT NULL DEFAULT '',
            host       TEXT    NOT NULL DEFAULT 'localhost',
            port       INTEGER NOT NULL DEFAULT 5432,
            database   TEXT    NOT NULL DEFAULT '',
            username   TEXT    NOT NULL DEFAULT '',
            password   TEXT    NOT NULL DEFAULT '',
            color      TEXT    NOT NULL DEFAULT '#6366f1',
            created_at INTEGER NOT NULL DEFAULT (unixepoch())
        );

        CREATE TABLE IF NOT EXISTS history (
            id          INTEGER PRIMARY KEY AUTOINCREMENT,
            sql         TEXT    NOT NULL,
            executed_at INTEGER NOT NULL DEFAULT (unixepoch())
        );

        CREATE INDEX IF NOT EXISTS idx_history_ts ON history(executed_at DESC);

        CREATE TABLE IF NOT EXISTS collection (
            id         INTEGER PRIMARY KEY AUTOINCREMENT,
            name       TEXT    NOT NULL,
            sql        TEXT    NOT NULL,
            created_at INTEGER NOT NULL DEFAULT (unixepoch())
        );

        CREATE TABLE IF NOT EXISTS settings (
            key   TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );

        INSERT OR IGNORE INTO settings(key, value) VALUES ('history_max_count', '500');
        INSERT OR IGNORE INTO settings(key, value) VALUES ('history_retention_days', '30');
    ")?;
    Ok(())
}

// ── Connections ──────────────────────────────────────────────────────────────

pub fn list_connections(db: &Db) -> Result<Vec<crate::models::Connection>> {
    let conn = db.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, name, grp, host, port, database, username, password, color
         FROM connections ORDER BY name",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(crate::models::Connection {
            id:       row.get(0)?,
            name:     row.get(1)?,
            grp:      row.get(2)?,
            host:     row.get(3)?,
            port:     row.get(4)?,
            database: row.get(5)?,
            username: row.get(6)?,
            password: row.get(7)?,
            color:    row.get(8)?,
        })
    })?;
    rows.collect()
}

pub fn insert_connection(db: &Db, c: &NewConnection) -> Result<i64> {
    let conn = db.lock().unwrap();
    conn.execute(
        "INSERT INTO connections(name, grp, host, port, database, username, password, color)
         VALUES(?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
        params![c.name, c.grp, c.host, c.port, c.database, c.username, c.password, c.color],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_connection(db: &Db, id: i64) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute("DELETE FROM connections WHERE id = ?1", params![id])?;
    Ok(())
}

// ── History ──────────────────────────────────────────────────────────────────

pub fn insert_history(db: &Db, sql: &str) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute("INSERT INTO history(sql) VALUES(?1)", params![sql])?;
    Ok(())
}

pub fn list_history(db: &Db, limit: i64) -> Result<Vec<HistoryEntry>> {
    let conn = db.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, sql, executed_at FROM history ORDER BY executed_at DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit], |row| {
        Ok(HistoryEntry {
            id:          row.get(0)?,
            sql:         row.get(1)?,
            executed_at: row.get(2)?,
        })
    })?;
    rows.collect()
}

pub fn delete_history_entry(db: &Db, id: i64) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute("DELETE FROM history WHERE id = ?1", params![id])?;
    Ok(())
}

pub fn clear_history(db: &Db) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute("DELETE FROM history", [])?;
    Ok(())
}

pub fn prune_history(db: &Db, max_count: i64, max_age_days: i64) -> Result<()> {
    let conn = db.lock().unwrap();
    // Remove entries beyond max_count (keep most recent)
    conn.execute(
        "DELETE FROM history WHERE id NOT IN (
             SELECT id FROM history ORDER BY executed_at DESC LIMIT ?1
         )",
        params![max_count],
    )?;
    // Remove entries older than max_age_days (0 = keep forever)
    if max_age_days > 0 {
        conn.execute(
            "DELETE FROM history WHERE executed_at < unixepoch() - ?1 * 86400",
            params![max_age_days],
        )?;
    }
    Ok(())
}

// ── Collection ───────────────────────────────────────────────────────────────

pub fn list_collection(db: &Db) -> Result<Vec<CollectionEntry>> {
    let conn = db.lock().unwrap();
    let mut stmt = conn.prepare(
        "SELECT id, name, sql, created_at FROM collection ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(CollectionEntry {
            id:         row.get(0)?,
            name:       row.get(1)?,
            sql:        row.get(2)?,
            created_at: row.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn insert_collection(db: &Db, name: &str, sql: &str) -> Result<i64> {
    let conn = db.lock().unwrap();
    conn.execute(
        "INSERT INTO collection(name, sql) VALUES(?1, ?2)",
        params![name, sql],
    )?;
    Ok(conn.last_insert_rowid())
}

pub fn delete_collection(db: &Db, id: i64) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute("DELETE FROM collection WHERE id = ?1", params![id])?;
    Ok(())
}

// ── Settings ─────────────────────────────────────────────────────────────────

pub fn load_settings(db: &Db) -> Result<AppSettings> {
    let conn = db.lock().unwrap();
    let get = |key: &str| -> Result<i64> {
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .map(|v| v.parse::<i64>().unwrap_or(0))
    };
    Ok(AppSettings {
        history_max_count:      get("history_max_count").unwrap_or(500),
        history_retention_days: get("history_retention_days").unwrap_or(30),
    })
}

pub fn save_settings(db: &Db, s: &AppSettings) -> Result<()> {
    let conn = db.lock().unwrap();
    conn.execute(
        "INSERT OR REPLACE INTO settings(key, value) VALUES('history_max_count', ?1)",
        params![s.history_max_count.to_string()],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO settings(key, value) VALUES('history_retention_days', ?1)",
        params![s.history_retention_days.to_string()],
    )?;
    Ok(())
}

// ── Workspace ─────────────────────────────────────────────────────────────────

pub fn save_workspace(db: &Db, active_connection_id: Option<i64>, console_sql: &str) -> Result<()> {
    let conn = db.lock().unwrap();
    let id_str = active_connection_id.map(|id| id.to_string()).unwrap_or_default();
    conn.execute(
        "INSERT OR REPLACE INTO settings(key, value) VALUES('workspace_connection_id', ?1)",
        params![id_str],
    )?;
    conn.execute(
        "INSERT OR REPLACE INTO settings(key, value) VALUES('workspace_console_sql', ?1)",
        params![console_sql],
    )?;
    Ok(())
}

pub fn load_workspace(db: &Db) -> Result<(Option<i64>, String)> {
    let conn = db.lock().unwrap();
    let get = |key: &str| -> Option<String> {
        conn.query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get::<_, String>(0),
        )
        .ok()
    };
    let conn_id = get("workspace_connection_id")
        .filter(|s| !s.is_empty())
        .and_then(|s| s.parse::<i64>().ok());
    let sql = get("workspace_console_sql").unwrap_or_default();
    Ok((conn_id, sql))
}

// ── Tests ─────────────────────────────────────────────────────────────────────

#[cfg(test)]
mod tests {
    use super::*;

    fn in_memory() -> Db {
        let db = Arc::new(Mutex::new(Connection::open_in_memory().unwrap()));
        migrate(&db).unwrap();
        db
    }

    #[test]
    fn test_connections_crud() {
        let db = in_memory();
        let new = NewConnection {
            name: "local".into(),
            host: "localhost".into(),
            port: 5432,
            database: "postgres".into(),
            username: "postgres".into(),
            ..Default::default()
        };
        let id = insert_connection(&db, &new).unwrap();
        let list = list_connections(&db).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id);
        assert_eq!(list[0].name, "local");
        delete_connection(&db, id).unwrap();
        assert!(list_connections(&db).unwrap().is_empty());
    }

    #[test]
    fn test_history_crud_and_prune() {
        let db = in_memory();
        for i in 0..10 {
            insert_history(&db, &format!("SELECT {i}")).unwrap();
        }
        let entries = list_history(&db, 100).unwrap();
        assert_eq!(entries.len(), 10);

        prune_history(&db, 5, 0).unwrap();
        let after = list_history(&db, 100).unwrap();
        assert_eq!(after.len(), 5);

        let first_id = after[0].id;
        delete_history_entry(&db, first_id).unwrap();
        assert_eq!(list_history(&db, 100).unwrap().len(), 4);

        clear_history(&db).unwrap();
        assert!(list_history(&db, 100).unwrap().is_empty());
    }

    #[test]
    fn test_collection_crud() {
        let db = in_memory();
        let id = insert_collection(&db, "my query", "SELECT 1").unwrap();
        let list = list_collection(&db).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].id, id);
        assert_eq!(list[0].sql, "SELECT 1");
        delete_collection(&db, id).unwrap();
        assert!(list_collection(&db).unwrap().is_empty());
    }

    #[test]
    fn test_settings_round_trip() {
        let db = in_memory();
        let s = AppSettings {
            history_max_count: 42,
            history_retention_days: 7,
        };
        save_settings(&db, &s).unwrap();
        let loaded = load_settings(&db).unwrap();
        assert_eq!(loaded.history_max_count, 42);
        assert_eq!(loaded.history_retention_days, 7);
    }
}
