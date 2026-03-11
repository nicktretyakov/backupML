use crate::core::errors::BackupResult;
use crate::core::types::{FileMetadata, FileType, CompressionParams};
use burn::tensor::backend::Backend;
use std::path::Path;

#[async_trait::async_trait]
pub trait FileOperations: Send + Sync {
    async fn read_file(&self, path: &Path) -> BackupResult<Vec<u8>>;
    async fn write_file(&self, path: &Path, data: &[u8]) -> BackupResult<()>;
    async fn exists(&self, path: &Path) -> bool;
}

#[async_trait::async_trait]
pub trait CryptoOperations: Send + Sync {
    async fn encrypt(&self, data: &[u8]) -> BackupResult<Vec<u8>>;
    async fn decrypt(&self, data: &[u8]) -> BackupResult<Vec<u8>>;
    async fn generate_key(&self) -> BackupResult<Vec<u8>>;
    async fn hash(&self, data: &[u8]) -> BackupResult<String>;
}

#[async_trait::async_trait]
pub trait MLOperations<B: Backend>: Send + Sync {
    async fn predict_priority(&self, features: &[f32]) -> BackupResult<f32>;
    async fn detect_anomaly(&self, data: &[f32], threshold: f32) -> BackupResult<bool>;
}

#[async_trait::async_trait]
pub trait DistributedStorage: Send + Sync {
    async fn store_shard(&self, shard_id: &str, data: &[u8]) -> BackupResult<()>;
    async fn retrieve_shard(&self, shard_id: &str) -> BackupResult<Vec<u8>>;
    async fn delete_shard(&self, shard_id: &str) -> BackupResult<()>;
}

#[async_trait::async_trait]
pub trait QuantumOptimizer: Send + Sync {
    async fn optimize_backup_schedule(&self, files: &[FileMetadata]) -> BackupResult<Vec<usize>>;
    async fn optimize_shard_placement(&self, servers: &[String], shards: usize) -> BackupResult<Vec<usize>>;
    async fn calculate_optimal_compression(&self, file_type: FileType, priority: f32) -> BackupResult<CompressionParams>;
}