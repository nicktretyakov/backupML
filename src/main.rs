use anyhow::Result;
use backupML::{BackupConfig, BackupEngine, RecoveryEngine, RecoveryTarget, VERSION, init};
use burn_ndarray::NdArray;
use tracing::info;

type BurnBackend = NdArray;

#[tokio::main]
async fn main() -> Result<()> {
    init()?;
    info!("🚀 Quantum Backup System v{} starting...", VERSION);

    let config = BackupConfig::load()?;
    let backup_engine: BackupEngine<BurnBackend> = BackupEngine::new(config.clone()).await?;
    let summary = backup_engine.run_backup_cycle().await?;

    println!("\n=== 📊 Backup Summary ===");
    println!("Total files: {}", summary.total_files);
    println!("Processed: {}", summary.processed_files);
    println!("Total size: {} bytes", summary.total_size);
    println!("Duration: {:?}", summary.duration);
    println!("Shards created: {}", summary.shards_created);

    Ok(())
}
