use aes_gcm::{Aes256Gcm, KeyInit, AeadCore};
use aes_gcm::aead::Aead;
use aes_gcm::aead::generic_array::GenericArray;
use blake3::Hasher;
use rand::Rng;
use crate::core::errors::{BackupError, BackupResult};

pub struct QuantumResistantCrypto {
    key: Vec<u8>,
}

impl QuantumResistantCrypto {
    pub fn new(key: Vec<u8>) -> Self { Self { key } }
    
    pub fn generate_key() -> Vec<u8> {
        let mut rng = rand::thread_rng();
        let mut key = vec![0u8; 32];
        rng.fill(&mut key[..]);
        key
    }
}

#[async_trait::async_trait]
impl crate::core::traits::CryptoOperations for QuantumResistantCrypto {
    async fn encrypt(&self, data: &[u8]) -> BackupResult<Vec<u8>> {
        let key = GenericArray::from_slice(&self.key);
        let cipher = Aes256Gcm::new(key);
        let nonce = Aes256Gcm::generate_nonce(rand::thread_rng());
        cipher.encrypt(&nonce, data).map_err(|e| BackupError::EncryptionError { message: e.to_string() })
    }
    
    async fn decrypt(&self, data: &[u8]) -> BackupResult<Vec<u8>> {
        let key = GenericArray::from_slice(&self.key);
        let cipher = Aes256Gcm::new(key);
        let nonce = Aes256Gcm::generate_nonce(rand::thread_rng());
        cipher.decrypt(&nonce, data).map_err(|e| BackupError::EncryptionError { message: e.to_string() })
    }
    
    async fn generate_key(&self) -> BackupResult<Vec<u8>> {
        Ok(Self::generate_key())
    }
    
    async fn hash(&self, data: &[u8]) -> BackupResult<String> {
        let mut hasher = Hasher::new();
        hasher.update(data);
        Ok(hasher.finalize().to_hex().to_string())
    }
}