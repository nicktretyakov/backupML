use crate::core::errors::{BackupError, BackupResult};
use reed_solomon_erasure::galois_16::ReedSolomon;

pub struct ReedSolomonSharder {
    data_shards: usize,
    parity_shards: usize,
    encoder: ReedSolomon,
}

impl ReedSolomonSharder {
    pub fn new(data_shards: usize, parity_shards: usize) -> BackupResult<Self> {
        let encoder = ReedSolomon::new(data_shards, parity_shards).map_err(|e| {
            BackupError::ReedSolomonError {
                message: e.to_string(),
                missing_shards: 0,
            }
        })?;
        Ok(Self {
            data_shards,
            parity_shards,
            encoder,
        })
    }

    pub fn encode(&self, data: &[u8]) -> BackupResult<Vec<Vec<u8>>> {
        if data.is_empty() {
            return Ok(vec![Vec::new(); self.data_shards + self.parity_shards]);
        }

        // Convert bytes to [u8; 2] pairs (galois_16::Field::Elem = [u8; 2])
        let mut pairs: Vec<[u8; 2]> = Vec::with_capacity((data.len() + 1) / 2);
        for chunk in data.chunks(2) {
            let pair = if chunk.len() == 2 {
                [chunk[0], chunk[1]]
            } else {
                [chunk[0], 0]
            };
            pairs.push(pair);
        }

        // Calculate shard size in pairs
        let shard_size = (pairs.len() + self.data_shards - 1) / self.data_shards;

        // Create shards as Vec<Vec<[u8; 2]>> - NO Option for encode!
        let mut shards: Vec<Vec<[u8; 2]>> =
            vec![vec![[0u8; 2]; shard_size]; self.data_shards + self.parity_shards];

        // Distribute pairs across data shards
        for (i, &pair) in pairs.iter().enumerate() {
            let shard_idx = i % self.data_shards;
            let pair_idx = i / self.data_shards;
            if pair_idx < shard_size {
                shards[shard_idx][pair_idx] = pair;
            }
        }

        // Encode using reed-solomon-erasure API (Vec<Vec<[u8; 2]>> works!)
        self.encoder
            .encode(&mut shards)
            .map_err(|e| BackupError::ReedSolomonError {
                message: e.to_string(),
                missing_shards: 0,
            })?;

        // Convert [u8; 2] shards back to bytes
        let mut byte_shards = Vec::with_capacity(shards.len());
        for shard in shards {
            let mut bytes = Vec::with_capacity(shard.len() * 2);
            for pair in shard {
                bytes.extend_from_slice(&pair);
            }
            byte_shards.push(bytes);
        }

        Ok(byte_shards)
    }

    pub fn decode(&self, mut byte_shards: Vec<Vec<u8>>, present: &[bool]) -> BackupResult<Vec<u8>> {
        if byte_shards.len() != present.len() {
            return Err(BackupError::ReedSolomonError {
                message: "Shard count mismatch".to_string(),
                missing_shards: 0,
            });
        }

        // Check if we have enough shards
        let available = present.iter().filter(|&&b| b).count();
        if available < self.data_shards {
            return Err(BackupError::ReedSolomonError {
                message: "Insufficient shards for recovery".to_string(),
                missing_shards: self.data_shards - available,
            });
        }

        // Convert byte shards to Option<Vec<[u8; 2]>> for reconstruct API
        let mut shards: Vec<Option<Vec<[u8; 2]>>> = Vec::with_capacity(byte_shards.len());
        for (i, byte_shard) in byte_shards.iter().enumerate() {
            if !present[i] {
                shards.push(None);
            } else {
                let mut pair_shard = Vec::with_capacity((byte_shard.len() + 1) / 2);
                for chunk in byte_shard.chunks(2) {
                    let pair = if chunk.len() == 2 {
                        [chunk[0], chunk[1]]
                    } else {
                        [chunk[0], 0]
                    };
                    pair_shard.push(pair);
                }
                shards.push(Some(pair_shard));
            }
        }

        // Reconstruct missing shards
        self.encoder
            .reconstruct(&mut shards)
            .map_err(|e| BackupError::ReedSolomonError {
                message: e.to_string(),
                missing_shards: present.iter().filter(|&&b| !b).count(),
            })?;

        // Assemble original data from data shards only
        let mut pairs = Vec::new();
        let shard_size = shards[0].as_ref().map(|s| s.len()).unwrap_or(0);

        for pair_idx in 0..shard_size {
            for shard_idx in 0..self.data_shards {
                if let Some(ref shard) = shards[shard_idx] {
                    if pair_idx < shard.len() {
                        pairs.push(shard[pair_idx]);
                    }
                }
            }
        }

        // Convert [u8; 2] pairs back to bytes
        let mut data = Vec::with_capacity(pairs.len() * 2);
        for pair in pairs {
            data.extend_from_slice(&pair);
        }

        Ok(data)
    }

    pub fn total_shards(&self) -> usize {
        self.data_shards + self.parity_shards
    }

    pub fn can_recover(&self, available: usize) -> bool {
        available >= self.data_shards
    }
}
