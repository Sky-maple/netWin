use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("参数校验失败: {0}")]
    Validation(String),

    #[error("需要用户二次确认: {0}")]
    ConfirmationRequired(String),

    #[error("命令执行超时（超过 {0} 秒）")]
    Timeout(u64),

    #[error("命令已被用户取消")]
    Cancelled,

    #[error("系统进程执行失败: {0}")]
    Process(String),

    #[error("Windows 系统 API 调用失败: {0}")]
    SystemApi(String),

    #[error("本地数据库错误: {0}")]
    Database(String),
}

#[derive(Debug, Serialize)]
pub struct SerializedError {
    pub code: &'static str,
    pub message: String,
}

impl Serialize for AppError {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let code = match self {
            AppError::Validation(_) => "VALIDATION_ERROR",
            AppError::ConfirmationRequired(_) => "CONFIRMATION_REQUIRED",
            AppError::Timeout(_) => "TIMEOUT",
            AppError::Cancelled => "CANCELLED",
            AppError::Process(_) => "PROCESS_ERROR",
            AppError::SystemApi(_) => "SYSTEM_API_ERROR",
            AppError::Database(_) => "DATABASE_ERROR",
        };
        SerializedError {
            code,
            message: self.to_string(),
        }
        .serialize(serializer)
    }
}

impl From<rusqlite::Error> for AppError {
    fn from(err: rusqlite::Error) -> Self {
        AppError::Database(err.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;
