use std::sync::atomic::{AtomicU64, Ordering};

static BACKUPS_COMPLETED: AtomicU64 = AtomicU64::new(0);
static FILES_PROCESSED: AtomicU64 = AtomicU64::new(0);
static BYTES_BACKED_UP: AtomicU64 = AtomicU64::new(0);

pub fn setup_metrics() {
    tracing::info!("Metrics initialized");
}

pub fn increment_backups_completed() {
    BACKUPS_COMPLETED.fetch_add(1, Ordering::SeqCst);
}

pub fn increment_files_processed(count: u64) {
    FILES_PROCESSED.fetch_add(count, Ordering::SeqCst);
}

pub fn add_bytes_backed_up(bytes: u64) {
    BYTES_BACKED_UP.fetch_add(bytes, Ordering::SeqCst);
}

pub fn get_backups_completed() -> u64 {
    BACKUPS_COMPLETED.load(Ordering::SeqCst)
}

pub fn get_files_processed() -> u64 {
    FILES_PROCESSED.load(Ordering::SeqCst)
}

pub fn get_bytes_backed_up() -> u64 {
    BYTES_BACKED_UP.load(Ordering::SeqCst)
}
