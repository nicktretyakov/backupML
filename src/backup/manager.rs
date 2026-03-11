use std::sync::Arc;
use tokio::sync::RwLock;
use burn::tensor::backend::Backend;
use crate::config::BackupConfig;
use crate::core::errors::{BackupError, BackupResult};
use crate::core::types::BackupSummary;
use super::engine::BackupEngine;

pub struct BackupManager<B: Backend> {
    engine: Arc<RwLock<Option<BackupEngine<B>>>>,
    config: BackupConfig,
    is_running: Arc<RwLock<bool>>,
}

impl<B: Backend> BackupManager<B> {
    pub fn new(config: BackupConfig) -> Self {
        Self {
            engine: Arc::new(RwLock::new(None)),
            config,
            is_running: Arc::new(RwLock::new(false)),
        }
    }
    
    pub async fn initialize(&self) -> BackupResult<()> {
        let engine = BackupEngine::<B>::new(self.config.clone()).await?;
        let mut engine_lock = self.engine.write().await;
        *engine_lock = Some(engine);
        Ok(())
    }
    
    pub async fn run_backup(&self) -> BackupResult<BackupSummary> {
        let engine_lock = self.engine.read().await;
        let engine = engine_lock.as_ref().ok_or_else(|| BackupError::InternalError {
            message: "Backup engine not initialized".to_string(),
        })?;
        
        let mut running = self.is_running.write().await;
        if *running {
            return Err(BackupError::InternalError {
                message: "Backup already in progress".to_string(),
            });
        }
        *running = true;
        drop(running);
        
        let result = engine.run_backup_cycle().await;
        
        let mut running = self.is_running.write().await;
        *running = false;
        
        result
    }
    
    pub async fn is_backup_running(&self) -> bool {
        *self.is_running.read().await
    }
}