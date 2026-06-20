// 错误类型定义

use thiserror::Error;

#[derive(Error, Debug)]
pub enum LocalPassError {
    #[error("主密码错误")]
    WrongMasterPassword,
    
    #[error("数据库已损坏")]
    DatabaseCorrupted,
    
    #[error("数据库被篡改")]
    DatabaseTampered,
    
    #[error("恢复密钥无效")]
    InvalidRecoveryKey,
    
    #[error("加密/解密失败: {0}")]
    CryptoError(String),
    
    #[error("数据库错误: {0}")]
    DatabaseError(#[from] rusqlite::Error),
    
    #[error("IO 错误: {0}")]
    IoError(#[from] std::io::Error),
    
    #[error("JSON 解析错误: {0}")]
    JsonError(#[from] serde_json::Error),
    
    #[error("密码库已锁定")]
    VaultLocked,
    
    #[error("密码库未初始化")]
    VaultNotInitialized,
    
    #[error("自动填入失败: {0}")]
    AutofillError(String),
}

pub type Result<T> = std::result::Result<T, LocalPassError>;
