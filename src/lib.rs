pub mod backup;
pub mod config;
pub mod core;
pub mod crypto;
pub mod ml;
pub mod quantum;
pub mod recovery;
pub mod storage;
pub mod utils;

pub use backup::engine::BackupEngine;
pub use config::BackupConfig;
pub use core::errors::{BackupError, BackupResult};
pub use recovery::engine::RecoveryEngine;
pub use recovery::strategies::RecoveryTarget;

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn init() -> BackupResult<()> {
    utils::logging::setup_tracing()?;
    Ok(())
}
