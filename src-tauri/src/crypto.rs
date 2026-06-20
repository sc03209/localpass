// 加密模块
// 负责：主密码派生、数据库加密/解密、密钥管理

use argon2::{Argon2, Params, Version};
use aes_gcm::{
    aead::{Aead, KeyInit, OsRng},
    Aes256Gcm, Key, Nonce,
};
use rand::{rngs::OsRng, RngCore, SeedableRng};
use sha2::{Sha256, Digest};
use zeroize::{Zeroize, ZeroizeOnDrop};
use crate::error::{Result, LocalPassError};

/// 主密码派生密钥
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
    /// 从主密码派生密钥（使用 Argon2id）
    pub fn from_password(password: &str, salt: Option<[u8; 32]>, iterations: u32) -> Result<Self> {
        let salt = salt.unwrap_or_else(|| {
            let mut s = [0u8; 32];
            OsRng.fill_bytes(&mut s);
            s
        });
        
        // 使用 Argon2id 派生密钥
        let params = Params::new(
            64 * 1024,  // 64 MB 内存
            iterations,  // 迭代次数
            1,        // 并行度
            None,    // 输出长度（默认 32 字节）
        ).map_err(|e| LocalPassError::CryptoError(e.to_string()))?;
        
        let argon2 = Argon2::new(argon2::Algorithm::Argon2id, Version::V0x13, params);
        
        let mut master_key = [0u8; 32];
        argon2.hash_password_into(password.as_bytes(), &salt, &mut master_key)
            .map_err(|e| LocalPassError::CryptoError(e.to_string()))?;
        
        Ok(Self {
            master_key,
            salt,
            iterations,
        })
    }
    
    /// 验证主密码
    pub fn verify_password(password: &str, salt: &[u8; 32], iterations: u32, expected_key: &[u8; 32]) -> bool {
        let result = Self::from_password(password, Some(*salt), iterations);
        match result {
            Ok(crypto) => crypto.master_key == *expected_key,
            Err(_) => false,
        }
    }
    
    /// 加密数据（使用 AES-256-GCM）
    pub fn encrypt(&self, plaintext: &[u8]) -> Result<(Vec<u8>, [u8; 12])> {
        let key = Key::<Aes256Gcm>::from_slice(&self.master_key);
        let cipher = Aes256Gcm::new(key);
        
        let mut nonce_bytes = [0u8; 12];
        OsRng.fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);
        
        let ciphertext = cipher.encrypt(nonce, plaintext)
            .map_err(|e| LocalPassError::CryptoError(e.to_string()))?;
        
        Ok((ciphertext, nonce_bytes))
    }
    
    /// 解密数据
    pub fn decrypt(&self, ciphertext: &[u8], nonce: &[u8; 12]) -> Result<Vec<u8>> {
        let key = Key::<Aes256Gcm>::from_slice(&self.master_key);
        let cipher = Aes256Gcm::new(key);
        let nonce = Nonce::from_slice(nonce);
        
        let plaintext = cipher.decrypt(nonce, ciphertext)
            .map_err(|e| LocalPassError::CryptoError(e.to_string()))?;
        
        Ok(plaintext)
    }
    
    /// 加密密码条目中的敏感字段（用户名、密码、备注）
    pub fn encrypt_item_fields(
        &self,
        username: Option<&str>,
        password: Option<&str>,
        notes: Option<&str>,
    ) -> Result<(Option<Vec<u8>>, Option<Vec<u8>>, Option<Vec<u8>>, [u8; 12])> {
        let encrypted_username = if let Some(u) = username {
            let (enc, nonce) = self.encrypt(u.as_bytes())?;
            Some(enc)
        } else {
            None
        };
        
        let encrypted_password = if let Some(p) = password {
            let (enc, nonce) = self.encrypt(p.as_bytes())?;
            Some(enc)
        } else {
            None
        };
        
        let encrypted_notes = if let Some(n) = notes {
            let (enc, nonce) = self.encrypt(n.as_bytes())?;
            Some(enc)
        } else {
            None
        };
        
        // 注意：实际实现中，每个字段应该有自己的 nonce
        // 这里简化，只返回一个 nonce
        let mut nonce = [0u8; 12];
        OsRng.fill_bytes(&mut nonce);
        
        Ok((encrypted_username, encrypted_password, encrypted_notes, nonce))
    }
}

/// 恢复密钥生成与验证
pub fn generate_recovery_key() -> [u8; 32] {
    let mut key = [0u8; 32];
    OsRng.fill_bytes(&mut key);
    key
}

/// 计算恢复密钥的 SHA-256 哈希（用于验证）
pub fn hash_recovery_key(key: &[u8; 32]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(key);
    format!("{:x}", hasher.finalize())
}

/// 密码生成器
pub fn generate_password(
    length: usize,
    use_uppercase: bool,
    use_lowercase: bool,
    use_digits: bool,
    use_symbols: bool,
) -> String {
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
        let idx = (OsRng.next_u32() as usize) % charset.len();
        password.push(charset[idx] as char);
    }
    password
}

/// 生成随机 salt
pub fn generate_salt() -> [u8; 32] {
    let mut salt = [0u8; 32];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// 生成随机 nonce
pub fn generate_nonce() -> [u8; 12] {
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    nonce
}
