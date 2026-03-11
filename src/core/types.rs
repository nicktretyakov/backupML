use serde::{Serialize, Deserialize};
use std::path::PathBuf;
use std::time::Duration;
use uuid::Uuid;

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
pub struct FileIdentifier {
    pub path: PathBuf,
    pub uuid: Uuid,
}

impl FileIdentifier {
    pub fn new(path: PathBuf) -> Self { 
        Self { path, uuid: Uuid::new_v4() } 
    }
}

#[derive(Serialize, Deserialize, Debug, Clone, PartialEq, Eq, Hash)]
pub enum FileType {
    Text, 
    Code, 
    Binary, 
    Image, 
    Video, 
    Audio, 
    Database, 
    Archive, 
    Config, 
    Log, 
    Unknown,
}

impl FileType {
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_lowercase().as_str() {
            "txt" | "md" | "csv" | "json" | "xml" => FileType::Text,
            "rs" | "py" | "js" | "ts" | "cpp" | "java" => FileType::Code,
            "png" | "jpg" | "jpeg" | "gif" | "bmp" | "svg" => FileType::Image,
            "mp4" | "avi" | "mov" | "mkv" | "webm" => FileType::Video,
            "mp3" | "wav" | "flac" | "ogg" | "aac" => FileType::Audio,
            "db" | "sqlite" | "sql" => FileType::Database,
            "zip" | "tar" | "gz" | "rar" | "7z" => FileType::Archive,
            "yaml" | "yml" | "toml" | "ini" | "conf" => FileType::Config,
            "log" => FileType::Log,
            _ => FileType::Binary,
        }
    }
    
    pub fn to_encoded(&self) -> f32 {
        match self {
            FileType::Text => 0.0,
            FileType::Code => 1.0,
            FileType::Binary => 2.0,
            FileType::Image => 3.0,
            FileType::Video => 4.0,
            FileType::Audio => 5.0,
            FileType::Database => 6.0,
            FileType::Archive => 7.0,
            FileType::Config => 8.0,
            FileType::Log => 9.0,
            FileType::Unknown => 10.0,
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct FileMetadata {
    pub identifier: FileIdentifier,
    pub size: u64,
    pub last_modified: u64,
    pub created: u64,
    pub access_frequency: f32,
    pub entropy: f32,
    pub file_type: FileType,
    pub priority_score: f32,
    pub integrity_hash: String,
}

impl Default for FileMetadata {
    fn default() -> Self {
        Self {
            identifier: FileIdentifier::new(PathBuf::from("")),
            size: 0,
            last_modified: 0,
            created: 0,
            access_frequency: 0.0,
            entropy: 0.0,
            file_type: FileType::Unknown,
            priority_score: 0.5,
            integrity_hash: String::new(),
        }
    }
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CompressionParams {
    pub algorithm: String,
    pub level: u32,
}

impl Default for CompressionParams {
    fn default() -> Self {
        Self {
            algorithm: "zstd".to_string(),
            level: 3,
        }
    }
}

#[derive(Debug, Clone)]
pub struct BackupSummary {
    pub total_files: usize,
    pub processed_files: usize,
    pub total_size: u64,
    pub duration: Duration,
    pub anomalies_detected: usize,
    pub shards_created: usize,
}

impl Default for BackupSummary {
    fn default() -> Self {
        Self {
            total_files: 0,
            processed_files: 0,
            total_size: 0,
            duration: Duration::ZERO,
            anomalies_detected: 0,
            shards_created: 0,
        }
    }
}

#[derive(Debug, Clone)]
pub struct RecoverySummary {
    pub requested_files: usize,
    pub recovered_files: usize,
    pub total_size: u64,
    pub duration: Duration,
    pub anomalies_detected: usize,
}

impl Default for RecoverySummary {
    fn default() -> Self {
        Self {
            requested_files: 0,
            recovered_files: 0,
            total_size: 0,
            duration: Duration::ZERO,
            anomalies_detected: 0,
        }
    }
}