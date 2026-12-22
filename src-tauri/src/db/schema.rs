use rusqlite::Connection;

use crate::error::AppResult;

pub fn initialize_schema(conn: &Connection) -> AppResult<()> {
    conn.execute_batch(
        r#"
        PRAGMA journal_mode = WAL;
        PRAGMA foreign_keys = ON;

        CREATE TABLE IF NOT EXISTS command_history (
            id TEXT PRIMARY KEY,
            tool TEXT NOT NULL,
            command_line TEXT NOT NULL,
            target TEXT NOT NULL,
            status TEXT NOT NULL,
            exit_code INTEGER,
            duration_ms INTEGER NOT NULL,
            stdout TEXT NOT NULL,
            stderr TEXT NOT NULL,
            headline TEXT NOT NULL,
            error_hints_json TEXT NOT NULL,
            created_at TEXT NOT NULL
        );

        CREATE INDEX IF NOT EXISTS idx_command_history_created
            ON command_history(created_at DESC);

        CREATE TABLE IF NOT EXISTS learning_progress (
            lesson_id TEXT PRIMARY KEY,
            module_id TEXT NOT NULL,
            status TEXT NOT NULL,
            notes TEXT NOT NULL DEFAULT '',
            updated_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS command_mastery (
            command_id TEXT PRIMARY KEY,
            attempts INTEGER NOT NULL DEFAULT 0,
            best_score INTEGER NOT NULL DEFAULT 0,
            last_practiced_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS lab_records (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            lab_id TEXT NOT NULL,
            lab_type TEXT NOT NULL,
            score INTEGER NOT NULL,
            summary_json TEXT NOT NULL,
            completed_at TEXT NOT NULL
        );

        CREATE TABLE IF NOT EXISTS app_preferences (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        );
        "#,
    )?;
    Ok(())
}
