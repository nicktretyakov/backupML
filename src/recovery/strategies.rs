use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum RecoveryTarget {
    FullSystem,
    Directory(PathBuf),
    File(PathBuf),
    TimePoint(PathBuf, u64),
}

#[derive(Debug, Clone)]
pub enum RecoveryStrategy {
    CriticalFirst,
    Chronological,
    MLBased,
    Custom(Vec<PathBuf>),
}

impl Default for RecoveryStrategy {
    fn default() -> Self {
        RecoveryStrategy::CriticalFirst
    }
}