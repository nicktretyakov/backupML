use crate::core::errors::BackupResult;

pub fn setup_tracing() -> BackupResult<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::INFO)
        .with_thread_ids(true)
        .with_thread_names(true)
        .init();
    Ok(())
}

pub fn setup_tracing_debug() -> BackupResult<()> {
    tracing_subscriber::fmt()
        .with_max_level(tracing::Level::DEBUG)
        .with_thread_ids(true)
        .with_thread_names(true)
        .init();
    Ok(())
}