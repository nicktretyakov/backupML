use crate::config::BackupConfig;
use crate::core::errors::{BackupError, BackupResult};
use crate::core::traits::{CryptoOperations, FileOperations, QuantumOptimizer};
use crate::core::types::{BackupSummary, FileMetadata, FileType};
use crate::crypto::QuantumResistantCrypto;
use crate::ml::BackupPriorityPredictor;
use crate::quantum::QuantumBackupOptimizer;
use crate::storage::{DistributedBackupStorage, LocalFileHandler, ReedSolomonSharder};
use burn::tensor::backend::Backend;
use std::sync::Arc;
use tokio::sync::Semaphore;

pub struct BackupEngine<B: Backend> {
    config: BackupConfig,
    file_handler: Arc<LocalFileHandler>,
    crypto: Arc<QuantumResistantCrypto>,
    predictor: BackupPriorityPredictor<B>,
    storage: Arc<DistributedBackupStorage>,
    sharder: Arc<ReedSolomonSharder>,
    optimizer: Arc<QuantumBackupOptimizer>,
    semaphore: Arc<Semaphore>,
}

impl<B: Backend> BackupEngine<B> {
    pub async fn new(config: BackupConfig) -> BackupResult<Self> {
        let file_handler = Arc::new(LocalFileHandler::new());
        let crypto = Arc::new(QuantumResistantCrypto::new(
            QuantumResistantCrypto::generate_key(),
        ));
        let device = B::Device::default();
        let predictor = BackupPriorityPredictor::new(&device);
        let storage = Arc::new(DistributedBackupStorage::new(config.target_servers.clone()).await?);
        let sharder = Arc::new(ReedSolomonSharder::new(
            config.data_shards,
            config.parity_shards,
        )?);
        let optimizer = Arc::new(QuantumBackupOptimizer::new(
            config.quantum_qubits,
            config.quantum_iterations,
        ));
        let semaphore = Arc::new(Semaphore::new(config.max_concurrent_backups));

        Ok(Self {
            config,
            file_handler,
            crypto,
            predictor,
            storage,
            sharder,
            optimizer,
            semaphore,
        })
    }

    pub async fn run_backup_cycle(&self) -> BackupResult<BackupSummary> {
        let start_time = std::time::Instant::now();
        tracing::info!("Starting backup cycle");

        let files = self.collect_file_metadata().await?;
        tracing::info!("Collected {} files for backup", files.len());

        let prioritized = self.predict_priorities(&files).await?;
        let order = self
            .optimizer
            .optimize_backup_schedule(&prioritized)
            .await?;

        let mut total_size = 0u64;
        let mut processed = 0usize;

        for &idx in &order {
            if idx >= prioritized.len() {
                continue;
            }
            match self.backup_file(&prioritized[idx]).await {
                Ok(size) => {
                    total_size += size;
                    processed += 1;
                }
                Err(e) => {
                    tracing::warn!("Failed to backup file: {}", e);
                }
            }
        }

        let summary = BackupSummary {
            total_files: files.len(),
            processed_files: processed,
            total_size,
            duration: start_time.elapsed(),
            anomalies_detected: 0,
            shards_created: processed * (self.config.data_shards + self.config.parity_shards),
        };

        tracing::info!("Backup cycle completed: {} files processed", processed);
        Ok(summary)
    }

    async fn collect_file_metadata(&self) -> BackupResult<Vec<FileMetadata>> {
        let mut files = Vec::new();

        for dir in &self.config.source_dirs {
            if !dir.exists() {
                tracing::warn!("Directory does not exist: {}", dir.display());
                continue;
            }

            let entries = std::fs::read_dir(dir)?;
            for entry in entries.filter_map(|e| e.ok()) {
                if let Ok(meta) = self.process_entry(&entry) {
                    files.push(meta);
                }
            }
        }

        Ok(files)
    }

    fn process_entry(&self, entry: &std::fs::DirEntry) -> BackupResult<FileMetadata> {
        let path = entry.path();
        let fs_meta = entry.metadata()?;

        if fs_meta.is_dir() {
            return Err(BackupError::IoError {
                message: "Directories not supported".to_string(),
                path: Some(path.clone()),
            });
        }

        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_string();
        let path_buf = path.clone();

        let now = std::time::SystemTime::now()
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .map_err(|e| BackupError::TimeError {
                message: e.to_string(),
            })?;

        let modified = fs_meta
            .modified()
            .map_err(|e| BackupError::IoError {
                message: e.to_string(),
                path: Some(path.clone()),
            })?
            .duration_since(std::time::SystemTime::UNIX_EPOCH)
            .map_err(|e| BackupError::TimeError {
                message: e.to_string(),
            })?
            .as_secs();

        Ok(FileMetadata {
            identifier: crate::core::types::FileIdentifier::new(path_buf),
            size: fs_meta.len(),
            last_modified: modified,
            created: now.as_secs(),
            access_frequency: 1.0,
            entropy: 0.5,
            file_type: FileType::from_extension(&ext),
            priority_score: 0.5,
            integrity_hash: String::new(),
        })
    }

    async fn predict_priorities(&self, files: &[FileMetadata]) -> BackupResult<Vec<FileMetadata>> {
        let mut result = Vec::new();

        for file in files {
            let features = vec![
                (file.size as f32) / 1_000_000.0,
                (file.last_modified as f32) / 1_000_000_000.0,
                file.access_frequency,
                file.entropy,
                file.file_type.to_encoded(),
            ];

            let mut file = file.clone();
            file.priority_score = self.predictor.predict(&features)?;
            result.push(file);
        }

        Ok(result)
    }

    async fn backup_file(&self, file: &FileMetadata) -> BackupResult<u64> {
        let _permit = self
            .semaphore
            .acquire()
            .await
            .map_err(|e| BackupError::InternalError {
                message: e.to_string(),
            })?;

        let data = self.file_handler.read_file(&file.identifier.path).await?;
        let encrypted = self.crypto.encrypt(&data).await?;
        let _shards = self.sharder.encode(&encrypted)?;
        let _locations = self
            .storage
            .store_file(&file.identifier.uuid.to_string(), &encrypted)
            .await?;

        Ok(encrypted.len() as u64)
    }
}
