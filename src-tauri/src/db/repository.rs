use std::path::Path;
use std::sync::Mutex;

use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

use crate::commands::runner::CommandExecutionResult;
use crate::db::schema::initialize_schema;
use crate::error::{AppError, AppResult};

pub struct Database {
    conn: Mutex<Connection>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommandHistoryRow {
    pub id: String,
    pub tool: String,
    pub command_line: String,
    pub target: String,
    pub status: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub stdout: String,
    pub stderr: String,
    pub headline: String,
    pub error_hints: Vec<String>,
    pub created_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LearningProgressRow {
    pub lesson_id: String,
    pub module_id: String,
    pub status: String, // "not_started" | "in_progress" | "completed"
    pub notes: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommandMasteryRow {
    pub command_id: String,
    pub attempts: i64,
    pub best_score: i64,
    pub last_practiced_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LabRecordRow {
    pub id: i64,
    pub lab_id: String,
    pub lab_type: String,
    pub score: i64,
    pub summary_json: String,
    pub completed_at: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LearningStats {
    pub completed_lessons: i64,
    pub in_progress_lessons: i64,
    pub practiced_commands: i64,
    pub completed_labs: i64,
    pub total_diagnostics_run: i64,
}

impl Database {
    pub fn open(path: &Path) -> AppResult<Self> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| AppError::Database(format!("创建数据库目录失败: {}", e)))?;
        }
        let conn = Connection::open(path)?;
        initialize_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    #[cfg(test)]
    pub fn open_in_memory() -> AppResult<Self> {
        let conn = Connection::open_in_memory()?;
        initialize_schema(&conn)?;
        Ok(Self {
            conn: Mutex::new(conn),
        })
    }

    pub fn save_command_history(&self, res: &CommandExecutionResult) -> AppResult<()> {
        let status = if res.cancelled {
            "cancelled"
        } else if res.timed_out {
            "timeout"
        } else if res.exit_code == Some(0) {
            "success"
        } else {
            "warning"
        };
        let hints_json = serde_json::to_string(&res.parsed_summary.error_hints)
            .unwrap_or_else(|_| "[]".to_string());

        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute(
            r#"
            INSERT OR REPLACE INTO command_history
            (id, tool, command_line, target, status, exit_code, duration_ms, stdout, stderr, headline, error_hints_json, created_at)
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)
            "#,
            params![
                res.execution_id,
                res.tool,
                res.command_line,
                res.target,
                status,
                res.exit_code,
                res.duration_ms as i64,
                res.stdout,
                res.stderr,
                res.parsed_summary.headline,
                hints_json,
                res.created_at,
            ],
        )?;
        Ok(())
    }

    pub fn list_command_history(
        &self,
        limit: usize,
        tool_filter: Option<&str>,
    ) -> AppResult<Vec<CommandHistoryRow>> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let lim = limit.clamp(1, 200) as i64;

        let map_row = |row: &rusqlite::Row<'_>| -> rusqlite::Result<CommandHistoryRow> {
            let hints_str: String = row.get(10)?;
            let error_hints: Vec<String> =
                serde_json::from_str(&hints_str).unwrap_or_default();
            Ok(CommandHistoryRow {
                id: row.get(0)?,
                tool: row.get(1)?,
                command_line: row.get(2)?,
                target: row.get(3)?,
                status: row.get(4)?,
                exit_code: row.get(5)?,
                duration_ms: row.get::<_, i64>(6)?.max(0) as u64,
                stdout: row.get(7)?,
                stderr: row.get(8)?,
                headline: row.get(9)?,
                error_hints,
                created_at: row.get(11)?,
            })
        };

        let mut rows_out = Vec::new();
        if let Some(tool) = tool_filter.filter(|t| !t.trim().is_empty() && *t != "all") {
            let mut stmt = conn.prepare(
                r#"
                SELECT id, tool, command_line, target, status, exit_code, duration_ms, stdout, stderr, headline, error_hints_json, created_at
                FROM command_history
                WHERE tool = ?1
                ORDER BY created_at DESC
                LIMIT ?2
                "#,
            )?;
            let iter = stmt.query_map(params![tool, lim], map_row)?;
            for item in iter {
                rows_out.push(item?);
            }
        } else {
            let mut stmt = conn.prepare(
                r#"
                SELECT id, tool, command_line, target, status, exit_code, duration_ms, stdout, stderr, headline, error_hints_json, created_at
                FROM command_history
                ORDER BY created_at DESC
                LIMIT ?1
                "#,
            )?;
            let iter = stmt.query_map(params![lim], map_row)?;
            for item in iter {
                rows_out.push(item?);
            }
        }
        Ok(rows_out)
    }

    pub fn clear_command_history(&self) -> AppResult<()> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute("DELETE FROM command_history", [])?;
        Ok(())
    }

    pub fn upsert_learning_progress(
        &self,
        lesson_id: &str,
        module_id: &str,
        status: &str,
        notes: &str,
    ) -> AppResult<LearningProgressRow> {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute(
            r#"
            INSERT INTO learning_progress (lesson_id, module_id, status, notes, updated_at)
            VALUES (?1, ?2, ?3, ?4, ?5)
            ON CONFLICT(lesson_id) DO UPDATE SET
                module_id = excluded.module_id,
                status = excluded.status,
                notes = excluded.notes,
                updated_at = excluded.updated_at
            "#,
            params![lesson_id, module_id, status, notes, now],
        )?;
        Ok(LearningProgressRow {
            lesson_id: lesson_id.to_string(),
            module_id: module_id.to_string(),
            status: status.to_string(),
            notes: notes.to_string(),
            updated_at: now,
        })
    }

    pub fn list_learning_progress(&self) -> AppResult<Vec<LearningProgressRow>> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT lesson_id, module_id, status, notes, updated_at FROM learning_progress ORDER BY updated_at DESC",
        )?;
        let iter = stmt.query_map([], |row| {
            Ok(LearningProgressRow {
                lesson_id: row.get(0)?,
                module_id: row.get(1)?,
                status: row.get(2)?,
                notes: row.get(3)?,
                updated_at: row.get(4)?,
            })
        })?;
        let mut res = Vec::new();
        for item in iter {
            res.push(item?);
        }
        Ok(res)
    }

    pub fn record_command_mastery(&self, command_id: &str, score: i64) -> AppResult<CommandMasteryRow> {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let clamped = score.clamp(0, 100);
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute(
            r#"
            INSERT INTO command_mastery (command_id, attempts, best_score, last_practiced_at)
            VALUES (?1, 1, ?2, ?3)
            ON CONFLICT(command_id) DO UPDATE SET
                attempts = command_mastery.attempts + 1,
                best_score = MAX(command_mastery.best_score, excluded.best_score),
                last_practiced_at = excluded.last_practiced_at
            "#,
            params![command_id, clamped, now],
        )?;
        let row = conn.query_row(
            "SELECT command_id, attempts, best_score, last_practiced_at FROM command_mastery WHERE command_id = ?1",
            params![command_id],
            |r| {
                Ok(CommandMasteryRow {
                    command_id: r.get(0)?,
                    attempts: r.get(1)?,
                    best_score: r.get(2)?,
                    last_practiced_at: r.get(3)?,
                })
            },
        )?;
        Ok(row)
    }

    pub fn list_command_mastery(&self) -> AppResult<Vec<CommandMasteryRow>> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT command_id, attempts, best_score, last_practiced_at FROM command_mastery",
        )?;
        let iter = stmt.query_map([], |r| {
            Ok(CommandMasteryRow {
                command_id: r.get(0)?,
                attempts: r.get(1)?,
                best_score: r.get(2)?,
                last_practiced_at: r.get(3)?,
            })
        })?;
        let mut res = Vec::new();
        for item in iter {
            res.push(item?);
        }
        Ok(res)
    }

    pub fn save_lab_record(
        &self,
        lab_id: &str,
        lab_type: &str,
        score: i64,
        summary_json: &str,
    ) -> AppResult<LabRecordRow> {
        let now = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();
        let clamped = score.clamp(0, 100);
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO lab_records (lab_id, lab_type, score, summary_json, completed_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![lab_id, lab_type, clamped, summary_json, now],
        )?;
        let id = conn.last_insert_rowid();
        Ok(LabRecordRow {
            id,
            lab_id: lab_id.to_string(),
            lab_type: lab_type.to_string(),
            score: clamped,
            summary_json: summary_json.to_string(),
            completed_at: now,
        })
    }

    pub fn list_lab_records(&self, limit: usize) -> AppResult<Vec<LabRecordRow>> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let mut stmt = conn.prepare(
            "SELECT id, lab_id, lab_type, score, summary_json, completed_at FROM lab_records ORDER BY completed_at DESC LIMIT ?1",
        )?;
        let iter = stmt.query_map(params![limit.clamp(1, 200) as i64], |r| {
            Ok(LabRecordRow {
                id: r.get(0)?,
                lab_id: r.get(1)?,
                lab_type: r.get(2)?,
                score: r.get(3)?,
                summary_json: r.get(4)?,
                completed_at: r.get(5)?,
            })
        })?;
        let mut res = Vec::new();
        for item in iter {
            res.push(item?);
        }
        Ok(res)
    }

    pub fn get_learning_stats(&self) -> AppResult<LearningStats> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let completed_lessons: i64 = conn.query_row(
            "SELECT COUNT(*) FROM learning_progress WHERE status = 'completed'",
            [],
            |r| r.get(0),
        )?;
        let in_progress_lessons: i64 = conn.query_row(
            "SELECT COUNT(*) FROM learning_progress WHERE status = 'in_progress'",
            [],
            |r| r.get(0),
        )?;
        let practiced_commands: i64 =
            conn.query_row("SELECT COUNT(*) FROM command_mastery", [], |r| r.get(0))?;
        let completed_labs: i64 = conn.query_row(
            "SELECT COUNT(DISTINCT lab_id) FROM lab_records",
            [],
            |r| r.get(0),
        )?;
        let total_diagnostics_run: i64 =
            conn.query_row("SELECT COUNT(*) FROM command_history", [], |r| r.get(0))?;

        Ok(LearningStats {
            completed_lessons,
            in_progress_lessons,
            practiced_commands,
            completed_labs,
            total_diagnostics_run,
        })
    }

    pub fn get_preference(&self, key: &str) -> AppResult<Option<String>> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        let val = conn
            .query_row(
                "SELECT value FROM app_preferences WHERE key = ?1",
                params![key],
                |r| r.get(0),
            )
            .optional()?;
        Ok(val)
    }

    pub fn set_preference(&self, key: &str, value: &str) -> AppResult<()> {
        let conn = self.conn.lock().map_err(|e| AppError::Database(e.to_string()))?;
        conn.execute(
            "INSERT INTO app_preferences (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
            params![key, value],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crud_learning_and_mastery() {
        let db = Database::open_in_memory().unwrap();
        let p = db
            .upsert_learning_progress("s1-ip", "stage-1", "completed", "掌握子网掩码")
            .unwrap();
        assert_eq!(p.status, "completed");

        let m1 = db.record_command_mastery("ping", 80).unwrap();
        assert_eq!(m1.attempts, 1);
        assert_eq!(m1.best_score, 80);

        let m2 = db.record_command_mastery("ping", 100).unwrap();
        assert_eq!(m2.attempts, 2);
        assert_eq!(m2.best_score, 100);

        db.save_lab_record("subnet-lab-1", "subnet", 95, "{}").unwrap();
        let stats = db.get_learning_stats().unwrap();
        assert_eq!(stats.completed_lessons, 1);
        assert_eq!(stats.practiced_commands, 1);
        assert_eq!(stats.completed_labs, 1);
    }
}
