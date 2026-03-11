use std::path::Path;
use crate::core::errors::{BackupError, BackupResult};

pub struct LocalFileHandler;

impl LocalFileHandler {
    pub fn new() -> Self { 
        Self 
    }
}

impl Default for LocalFileHandler {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait::async_trait]
impl crate::core::traits::FileOperations for LocalFileHandler {
    async fn read_file(&self, path: &Path) -> BackupResult<Vec<u8>> {
        std::fs::read(path).map_err(|e| BackupError::IoError { 
            message: e.to_string(), 
            path: Some(path.to_path_buf()) 
        })
    }
    
    async fn write_file(&self, path: &Path, data: &[u8]) -> BackupResult<()> {
        if let Some(parent) = path.parent() { 
            std::fs::create_dir_all(parent).ok(); 
        }
        std::fs::write(path, data).map_err(|e| BackupError::IoError { 
            message: e.to_string(), 
            path: Some(path.to_path_buf()) 
        })
    }
    
    async fn exists(&self, path: &Path) -> bool {
        path.exists()
    }
}