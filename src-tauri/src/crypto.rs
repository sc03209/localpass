// 加密模块（简化版）
// 暂时只保留密码生成器，加密逻辑后面用 SQLCipher 实现

use rand::{rngs::OsRng, RngCore};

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

/// 生成随机 salt（用于 Argon2id）
pub fn generate_salt() -> [u8; 32] {
    let mut salt = [0u8; 32];
    OsRng.fill_bytes(&mut salt);
    salt
}

/// 生成随机 nonce（用于 AES-GCM）
pub fn generate_nonce() -> [u8; 12] {
    let mut nonce = [0u8; 12];
    OsRng.fill_bytes(&mut nonce);
    nonce
}
