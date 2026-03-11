use thiserror::Error;
use std::path::PathBuf;

#[derive(Error, Debug, Clone)]
pub enum BackupError {
    #[error("IO ошибка: {message}")]
    IoError { message: String, path: Option<PathBuf> },
    #[error("Сетевая ошибка: {message}")]
    NetworkError { message: String, server: Option<String> },
    #[error("Ошибка шифрования: {message}")]
    EncryptionError { message: String },
    #[error("Ошибка ML модели: {message}")]
    MLModelError { message: String, model_name: String },
    #[error("Ошибка Reed-Solomon: {message}")]
    ReedSolomonError { message: String, missing_shards: usize },
    #[error("Внутренняя ошибка: {message}")]
    InternalError { message: String },
    #[error("Файл не найден: {path}")]
    FileNotFound { path: PathBuf },
    #[error("Таймаут: {operation}")]
    Timeout { operation: String },
    #[error("Ошибка времени: {message}")]
    TimeError { message: String },
}

pub type BackupResult<T> = Result<T, BackupError>;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorSeverity { Info, Warning, Error, Critical }

impl From<std::io::Error> for BackupError {
    fn from(err: std::io::Error) -> Self {
        BackupError::IoError { message: err.to_string(), path: None }
    }
}

impl From<std::time::SystemTimeError> for BackupError {
    fn from(err: std::time::SystemTimeError) -> Self {
        BackupError::TimeError { message: err.to_string() }
    }
}