pub mod errors;
pub mod traits;
pub mod types;

pub use errors::{BackupError, BackupResult, ErrorSeverity};
pub use types::{FileMetadata, FileType, BackupSummary, RecoverySummary, CompressionParams};