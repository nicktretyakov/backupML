use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use crate::core::errors::BackupResult;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BackupConfig {
    pub source_dirs: Vec<PathBuf>,
    pub target_servers: Vec<String>,
    pub encryption_key: Vec<u8>,
    pub ml_model_path: PathBuf,
    pub anomaly_threshold: f32,
    pub max_concurrent_backups: usize,
    pub max_concurrent_io: usize,
    pub data_shards: usize,
    pub parity_shards: usize,
    pub quantum_qubits: usize,
    pub quantum_iterations: usize,
}

impl Default for BackupConfig {
    fn default() -> Self {
        Self {
            source_dirs: vec![PathBuf::from("/tmp/backup_source")],
            target_servers: vec!["http://localhost:8080".to_string()],
            encryption_key: rand::random::<[u8; 32]>().to_vec(),
            ml_model_path: PathBuf::from("/tmp/model.bin"),
            anomaly_threshold: 0.7,
            max_concurrent_backups: 5,
            max_concurrent_io: 20,
            data_shards: 4,
            parity_shards: 2,
            quantum_qubits: 8,
            quantum_iterations: 50,
        }
    }
}

impl BackupConfig {
    pub fn load() -> BackupResult<Self> {
        Ok(Self::default())
    }
}