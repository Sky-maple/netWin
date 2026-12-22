mod commands;
mod db;
mod error;
mod security;
mod system;

use std::path::PathBuf;
use std::sync::Arc;

use tauri::{Manager, State};

use crate::commands::runner::{execute_diagnostic, CommandExecutionResult, RunningTasks};
use crate::db::repository::{
    CommandHistoryRow, CommandMasteryRow, Database, LabRecordRow, LearningProgressRow,
    LearningStats,
};
use crate::error::{AppError, AppResult};
use crate::security::validator::DiagnosticRequest;
use crate::system::connections::{list_active_connections, ConnectionEntry};
use crate::system::net_info::{
    build_network_overview, get_adapters, get_arp_cache, get_route_table, get_traffic_snapshot,
    ArpEntry, NetworkAdapterInfo, NetworkOverview, RouteEntry, TrafficSnapshot,
};
use crate::system::privilege::{get_privilege_status, PrivilegeStatus};

pub struct AppState {
    pub db: Arc<Database>,
    pub running_tasks: Arc<RunningTasks>,
}

#[tauri::command]
fn get_system_privilege() -> PrivilegeStatus {
    get_privilege_status()
}

#[tauri::command]
async fn get_network_adapters() -> AppResult<Vec<NetworkAdapterInfo>> {
    tokio::task::spawn_blocking(get_adapters)
        .await
        .map_err(|e| AppError::SystemApi(e.to_string()))?
}

#[tauri::command]
async fn get_network_overview() -> AppResult<NetworkOverview> {
    tokio::task::spawn_blocking(|| {
        let adapters = get_adapters()?;
        Ok(build_network_overview(&adapters))
    })
    .await
    .map_err(|e| AppError::SystemApi(e.to_string()))?
}

#[tauri::command]
async fn get_routes() -> AppResult<Vec<RouteEntry>> {
    tokio::task::spawn_blocking(get_route_table)
        .await
        .map_err(|e| AppError::SystemApi(e.to_string()))?
}

#[tauri::command]
async fn get_arp_entries() -> AppResult<Vec<ArpEntry>> {
    tokio::task::spawn_blocking(get_arp_cache)
        .await
        .map_err(|e| AppError::SystemApi(e.to_string()))?
}

#[tauri::command]
async fn get_live_traffic() -> AppResult<TrafficSnapshot> {
    tokio::task::spawn_blocking(get_traffic_snapshot)
        .await
        .map_err(|e| AppError::SystemApi(e.to_string()))?
}

#[tauri::command]
async fn get_network_connections() -> AppResult<Vec<ConnectionEntry>> {
    tokio::task::spawn_blocking(list_active_connections)
        .await
        .map_err(|e| AppError::SystemApi(e.to_string()))?
}

#[tauri::command]
async fn run_diagnostic_command(
    app: tauri::AppHandle,
    state: State<'_, AppState>,
    request: DiagnosticRequest,
    execution_id: Option<String>,
) -> AppResult<CommandExecutionResult> {
    execute_diagnostic(&app, &state.db, &state.running_tasks, request, execution_id).await
}

#[tauri::command]
async fn cancel_diagnostic_command(
    state: State<'_, AppState>,
    execution_id: String,
) -> AppResult<bool> {
    Ok(state.running_tasks.cancel(&execution_id).await)
}

#[tauri::command]
async fn list_command_history(
    state: State<'_, AppState>,
    limit: Option<usize>,
    tool_filter: Option<String>,
) -> AppResult<Vec<CommandHistoryRow>> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || {
        db.list_command_history(limit.unwrap_or(50), tool_filter.as_deref())
    })
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn clear_command_history(state: State<'_, AppState>) -> AppResult<()> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.clear_command_history())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn save_learning_progress(
    state: State<'_, AppState>,
    lesson_id: String,
    module_id: String,
    status: String,
    notes: String,
) -> AppResult<LearningProgressRow> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || {
        db.upsert_learning_progress(&lesson_id, &module_id, &status, &notes)
    })
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn list_learning_progress(state: State<'_, AppState>) -> AppResult<Vec<LearningProgressRow>> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.list_learning_progress())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn record_command_mastery(
    state: State<'_, AppState>,
    command_id: String,
    score: i64,
) -> AppResult<CommandMasteryRow> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.record_command_mastery(&command_id, score))
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn list_command_mastery(state: State<'_, AppState>) -> AppResult<Vec<CommandMasteryRow>> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.list_command_mastery())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn save_lab_record(
    state: State<'_, AppState>,
    lab_id: String,
    lab_type: String,
    score: i64,
    summary_json: String,
) -> AppResult<LabRecordRow> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || {
        db.save_lab_record(&lab_id, &lab_type, score, &summary_json)
    })
    .await
    .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn list_lab_records(
    state: State<'_, AppState>,
    limit: Option<usize>,
) -> AppResult<Vec<LabRecordRow>> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.list_lab_records(limit.unwrap_or(50)))
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn get_learning_stats(state: State<'_, AppState>) -> AppResult<LearningStats> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.get_learning_stats())
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn get_preference(state: State<'_, AppState>, key: String) -> AppResult<Option<String>> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.get_preference(&key))
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

#[tauri::command]
async fn set_preference(
    state: State<'_, AppState>,
    key: String,
    value: String,
) -> AppResult<()> {
    let db = Arc::clone(&state.db);
    tokio::task::spawn_blocking(move || db.set_preference(&key, &value))
        .await
        .map_err(|e| AppError::Database(e.to_string()))?
}

fn resolve_db_path(app: &tauri::AppHandle) -> PathBuf {
    if let Ok(dir) = app.path().app_local_data_dir() {
        return dir.join("netlab.db");
    }
    if let Ok(local_app) = std::env::var("LOCALAPPDATA") {
        return PathBuf::from(local_app).join("NetLabDesktop").join("netlab.db");
    }
    PathBuf::from("netlab.db")
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            let db_path = resolve_db_path(app.handle());
            let db = Database::open(&db_path)
                .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;

            app.manage(AppState {
                db: Arc::new(db),
                running_tasks: Arc::new(RunningTasks::default()),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_system_privilege,
            get_network_adapters,
            get_network_overview,
            get_routes,
            get_arp_entries,
            get_live_traffic,
            get_network_connections,
            run_diagnostic_command,
            cancel_diagnostic_command,
            list_command_history,
            clear_command_history,
            save_learning_progress,
            list_learning_progress,
            record_command_mastery,
            list_command_mastery,
            save_lab_record,
            list_lab_records,
            get_learning_stats,
            get_preference,
            set_preference,
        ])
        .run(tauri::generate_context!())
        .expect("error while running NetLab Desktop");
}
