// 加密模块
// 负责：主密码派生、数据库加密/解密、密钥管理

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier},
    Argon2
};
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce
};
use rand::{rngs::OsRng as Rand0sRng, RngCore};
use zeroize::{Zeroize, ZeroizeOnDrop};
use crate::error::LocalPassError;

// 主密码派生密钥
pub struct VaultCrypto {
    pub master_key: [u8; 32],
    pub salt: [u8; 32],
    pub iterations: u32,
}

impl Zeroize for VaultCrypto {
    fn zeroize(&mut self) {
        self.master_key.zeroize();
        self.salt.zeroize();
    }
}

impl ZeroizeOnDrop for VaultCrypto {}

impl VaultCrypto {
    // 从主密码派生密钥
    pub fn from_password(password: &str, salt: Option<[u8; 32]>, iterations: u32) -> Self {
        let salt = salt.unwrap_or_else(|| {
            let mut s = [0u8; 32];
            Rand0sRng.fill_bytes(&mut s);
            s
        });
        
        // Argon2id 密钥派生
        let argon2 = Argon2::default();
        let salt_string = password_hash::SaltString::encode_b64(&salt).unwrap();
        let password_hash = argon2.hash_password(password.as_bytes(), &salt_string).unwrap();
        
        // 从哈希中提取密钥（简化处理，实际应使用更标准的方式）
        let hash_str = password_hash.to_string();
        let mut master_key = [0u8; 32];
        // 这里需要将密码哈希转换为 32 字节密钥
        // 实际实现时应该使用 HKDF 或类似方案
        // 这里先用简化版本
        use sha2::{Sha256, Digest};
        let mut hasher = Sha256::new();
        hasher.update(hash_str.as_bytes());
        let result = hasher.finalize();
        master_key.copy_from_slice(&result[..32]);
        
        Self {
            master_key,
            salt,
            iterations,
        }
    }
    
    // 验证主密码
    pub fn verify_password(password: &str, salt: &[u8; 32], hash: &str) -> bool {
        let parsed_hash = PasswordHash::new(hash).unwrap();
        Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok()
    }
    
    // 加密数据
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<(Vec<u8>, [u8; 12]), LocalPassError> {
        let key = Key::<Aes256Gcm>::from_slice(&self.master_key);
        let cipher = Aes256Gcm::new(key);
        
        let mut nonce_bytes = [0u8; 12];
        Rand0sRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        let ciphertext = cipher.encrypt(nonce, plaintext)
            .map_err(|e| LocalPassError::CryptoError(e.to_string()))?;
        
        Ok((ciphertext, nonce_bytes))
    }
    
    // 解密数据
    pub fn decrypt(&self, ciphertext: &[u8], nonce: &[u8; 12]) -> Result<Vec<u8>, LocalPassError> {
        let key = Key::<Aes256Gcm>::from_slice(&self.master_key);
        let cipher = Aes256Gcm::new(key);
        let nonce = Nonce::from_slice(nonce);
        
        let plaintext = cipher.decrypt(nonce, ciphertext)
            .map_err(|e| LocalPassError::CryptoError(e.to_string()))?;
        
        Ok(plaintext)
    }
}

// 恢复密钥生成与验证
pub fn generate_recovery_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    Rand0sRng.fill_bytes(&mut key);
    key
}

pub fn hash_recovery_key(key: &[u8; 32]) -> String {
    use sha2::{Sha256, Digest};
    let mut hasher = Sha256::new();
    hasher.update(key);
    format!("{:x}", hasher.finalize())
}

// 密码生成器
pub fn generate_password(length: usize, use_uppercase: bool, use_lowercase: bool, use_digits: bool, use_symbols: bool) -> String {
    let mut charset = Vec::new();
    if use_lowercase { charset.extend_from_slice(b"abcdefghijklmnopqrstuvwxyz"); }
    if use_uppercase { charset.extend_from_slice(b"ABCDEFGHIJKLMNOPQRSTUVWXYZ"); }
    if use_digits { charset.extend_from_slice(b"0123456789"); }
    if use_symbols { charset.extend_from_slice(b"!@#$%^&*()_+-=[]{}|;:,.<>?"); }
    
    if charset.is_empty() {
        charset.extend_from_slice(b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789");
    }
    
    let mut password = String::with_capacity(length);
    for _ in 0..length {
        let idx = Rand0sRng.next_u32() as usize % charset.len();
        password.push(charset[idx] as char);
    }
    password
}
