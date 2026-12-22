use std::collections::HashMap;
use std::process::Stdio;
use std::sync::Arc;
use std::time::Instant;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use tokio::sync::{oneshot, Mutex};
use tokio::time::{timeout, Duration};
use uuid::Uuid;

use crate::commands::parser::{analyze_output, ParsedSummary};
use crate::db::repository::Database;
use crate::error::{AppError, AppResult};
use crate::security::validator::{build_validated_command, DiagnosticRequest};
use crate::system::encoding::decode_windows_output;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x08000000;

#[derive(Default)]
pub struct RunningTasks {
    tasks: Mutex<HashMap<String, oneshot::Sender<()>>>,
}

impl RunningTasks {
    pub async fn register(&self, id: String, cancel_tx: oneshot::Sender<()>) {
        self.tasks.lock().await.insert(id, cancel_tx);
    }

    pub async fn unregister(&self, id: &str) {
        self.tasks.lock().await.remove(id);
    }

    pub async fn cancel(&self, id: &str) -> bool {
        if let Some(tx) = self.tasks.lock().await.remove(id) {
            let _ = tx.send(());
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct StreamChunkEvent {
    pub execution_id: String,
    pub stream: &'static str, // "stdout" | "stderr" | "meta"
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct CommandExecutionResult {
    pub execution_id: String,
    pub tool: String,
    pub command_line: String,
    pub target: String,
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub duration_ms: u64,
    pub timed_out: bool,
    pub cancelled: bool,
    pub truncated: bool,
    pub parsed_summary: ParsedSummary,
    pub created_at: String,
}

pub async fn execute_diagnostic(
    app: &AppHandle,
    db: &Arc<Database>,
    tasks: &Arc<RunningTasks>,
    req: DiagnosticRequest,
    execution_id: Option<String>,
) -> AppResult<CommandExecutionResult> {
    let validated = build_validated_command(&req)?;
    let exec_id = execution_id.unwrap_or_else(|| Uuid::new_v4().to_string());
    let started = Instant::now();

    let _ = app.emit(
        "diag://stream",
        StreamChunkEvent {
            execution_id: exec_id.clone(),
            stream: "meta",
            text: format!("> {}", validated.display_command),
        },
    );

    let mut cmd = Command::new(validated.program);
    cmd.args(&validated.args)
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());

    #[cfg(windows)]
    {
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    let mut child = cmd
        .spawn()
        .map_err(|e| AppError::Process(format!("无法启动 {}: {}", validated.program, e)))?;

    let mut child_stdout = child
        .stdout
        .take()
        .ok_or_else(|| AppError::Process("无法接管 stdout 管道".into()))?;
    let mut child_stderr = child
        .stderr
        .take()
        .ok_or_else(|| AppError::Process("无法接管 stderr 管道".into()))?;

    let (cancel_tx, mut cancel_rx) = oneshot::channel::<()>();
    tasks.register(exec_id.clone(), cancel_tx).await;

    let prefer_utf8 = validated.is_powershell;
    let max_out = validated.max_stdout_bytes;
    let max_err = validated.max_stderr_bytes;

    let app_out = app.clone();
    let id_out = exec_id.clone();
    let stdout_handle = tokio::spawn(async move {
        let mut total_buf = Vec::new();
        let mut chunk = [0u8; 2048];
        let mut truncated = false;
        loop {
            match child_stdout.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => {
                    let slice = &chunk[..n];
                    if total_buf.len() < max_out {
                        let remain = max_out - total_buf.len();
                        let take = remain.min(n);
                        total_buf.extend_from_slice(&slice[..take]);
                        if take < n {
                            truncated = true;
                        }
                    } else {
                        truncated = true;
                    }
                    let text = decode_windows_output(slice, prefer_utf8);
                    let _ = app_out.emit(
                        "diag://stream",
                        StreamChunkEvent {
                            execution_id: id_out.clone(),
                            stream: "stdout",
                            text,
                        },
                    );
                }
                Err(_) => break,
            }
        }
        (total_buf, truncated)
    });

    let app_err = app.clone();
    let id_err = exec_id.clone();
    let stderr_handle = tokio::spawn(async move {
        let mut total_buf = Vec::new();
        let mut chunk = [0u8; 1024];
        let mut truncated = false;
        loop {
            match child_stderr.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => {
                    let slice = &chunk[..n];
                    if total_buf.len() < max_err {
                        let remain = max_err - total_buf.len();
                        let take = remain.min(n);
                        total_buf.extend_from_slice(&slice[..take]);
                        if take < n {
                            truncated = true;
                        }
                    } else {
                        truncated = true;
                    }
                    let text = decode_windows_output(slice, prefer_utf8);
                    let _ = app_err.emit(
                        "diag://stream",
                        StreamChunkEvent {
                            execution_id: id_err.clone(),
                            stream: "stderr",
                            text,
                        },
                    );
                }
                Err(_) => break,
            }
        }
        (total_buf, truncated)
    });

    let mut timed_out = false;
    let mut cancelled = false;
    let mut need_kill = false;
    let mut exit_code: Option<i32> = None;

    {
        let wait_future = child.wait();
        tokio::pin!(wait_future);

        let deadline = Duration::from_secs(validated.timeout_secs);
        tokio::select! {
            res = timeout(deadline, &mut wait_future) => {
                match res {
                    Ok(Ok(status)) => {
                        exit_code = status.code();
                    }
                    Ok(Err(e)) => {
                        tasks.unregister(&exec_id).await;
                        return Err(AppError::Process(e.to_string()));
                    }
                    Err(_) => {
                        timed_out = true;
                        need_kill = true;
                    }
                }
            }
            _ = &mut cancel_rx => {
                cancelled = true;
                need_kill = true;
            }
        }
    }

    if need_kill {
        let _ = child.kill().await;
    }

    tasks.unregister(&exec_id).await;

    let (out_bytes, out_trunc) = stdout_handle.await.unwrap_or_default();
    let (err_bytes, err_trunc) = stderr_handle.await.unwrap_or_default();
    let truncated = out_trunc || err_trunc;

    let stdout_str = decode_windows_output(&out_bytes, prefer_utf8);
    let stderr_str = decode_windows_output(&err_bytes, prefer_utf8);
    let duration_ms = started.elapsed().as_millis() as u64;

    let parsed_summary = if cancelled {
        ParsedSummary {
            headline: "用户手动中止了命令执行".into(),
            metrics: vec![],
            error_hints: vec![],
        }
    } else {
        analyze_output(
            validated.tool_id,
            &stdout_str,
            &stderr_str,
            exit_code,
            timed_out,
        )
    };

    let created_at = chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string();

    let result = CommandExecutionResult {
        execution_id: exec_id,
        tool: validated.tool_id.to_string(),
        command_line: validated.display_command,
        target: validated.target_summary,
        stdout: stdout_str,
        stderr: stderr_str,
        exit_code,
        duration_ms,
        timed_out,
        cancelled,
        truncated,
        parsed_summary,
        created_at,
    };

    // 异步持久化执行记录到 SQLite
    let db_clone = Arc::clone(db);
    let record_clone = result.clone();
    let _ = tokio::task::spawn_blocking(move || db_clone.save_command_history(&record_clone)).await;

    Ok(result)
}
