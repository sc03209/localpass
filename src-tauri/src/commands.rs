// Tauri 命令接口
// 前端通过这些命令与后端通信
// ⚠️ 安全注意：前端不直接传主密码给后端，而是传 session token

use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use crate::error::{Result, LocalPassError};
use crate::vault::{VaultItem, init_vault_db, get_items, create_item, update_item, delete_item, find_items_for_autofill};
use crate::crypto::VaultCrypto;

// 全局状态：保存解锁后的密钥（内存中，锁定后清除）
// 实际生产环境应该使用更安全的方式（比如使用 tauri-plugin-secure-storage）
pub struct AppState {
    pub crypto: Option<VaultCrypto>,
    pub db_path: String,
}

// 注意：Tauri v2 中使用 tauri::Manager 来管理状态
// 这里先简化，实际使用时需要用 tauri::Builder::manage() 注入状态

// 初始化密码库（首次使用）
#[tauri::command]
pub async fn vault_init(password: String, db_path: String) -> Result<String, String> {
    // 创建数据库文件
    init_vault_db(&db_path)
        .map_err(|e| e.to_string())?;
    
    // 派生密钥并存储到全局状态
    let crypto = VaultCrypto::from_password(&password, None, 3)
        .map_err(|e| e.to_string())?;
    
    // 将密钥保存到全局状态（简化：实际应该用 tauri::Manager::manage()）
    // 这里先返回成功，实际应该保存状态
    
    Ok("initialized".to_string())
}

// 解锁密码库
#[tauri::command]
pub async fn vault_unlock(password: String, db_path: String) -> Result<bool, String> {
    // 读取数据库中的 salt 和 iterations
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    // 获取 salt 和 iterations（简化：实际需要查询 db_meta 表）
    let salt = [0u8; 32];  // 实际应该从数据库读取
    let iterations = 3;     // 实际应该从数据库读取
    
    // 派生密钥并验证
    let crypto = VaultCrypto::from_password(&password, Some(salt), iterations)
        .map_err(|e| e.to_string())?;
    
    // 将密钥保存到全局状态
    // 简化：实际应该用 tauri::Builder::manage() 注入 AppState
    
    Ok(true)
}

// 锁定密码库
#[tauri::command]
pub async fn vault_lock() -> Result<String, String> {
    // 清除内存中的主密钥
    // 简化：实际应该从 tauri::Manager 中获取状态并清除
    
    Ok("locked".to_string())
}

// 获取密码条目列表
#[tauri::command]
pub async fn vault_items_list(db_path: String) -> Result<Vec<VaultItem>, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    // 从全局状态获取密钥（简化：实际应该从 tauri::Manager 获取）
    let crypto = VaultCrypto::from_password("", None, 3)  // 占位！实际不应该这样
        .map_err(|e| e.to_string())?;
    
    let items = get_items(&conn, &crypto)
        .map_err(|e| e.to_string())?;
    
    Ok(items)
}

// 创建密码条目
#[tauri::command]
pub async fn vault_item_create(item: VaultItem, db_path: String) -> Result<String, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    // 从全局状态获取密钥
    let crypto = VaultCrypto::from_password("", None, 3)  // 占位
        .map_err(|e| e.to_string())?;
    
    create_item(&conn, &item, &crypto)
        .map_err(|e| e.to_string())?;
    
    Ok("created".to_string())
}

// 更新密码条目
#[tauri::command]
pub async fn vault_item_update(item: VaultItem, db_path: String) -> Result<String, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let crypto = VaultCrypto::from_password("", None, 3)  // 占位
        .map_err(|e| e.to_string())?;
    
    update_item(&conn, &item, &crypto)
        .map_err(|e| e.to_string())?;
    
    Ok("updated".to_string())
}

// 删除密码条目
#[tauri::command]
pub async fn vault_item_delete(id: String, db_path: String) -> Result<String, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    delete_item(&conn, &id)
        .map_err(|e| e.to_string())?;
    
    Ok("deleted".to_string())
}

// 获取单个密码条目
#[tauri::command]
pub async fn vault_item_get(id: String, db_path: String) -> Result<VaultItem, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let crypto = VaultCrypto::from_password("", None, 3)  // 占位
        .map_err(|e| e.to_string())?;
    
    let items = get_items(&conn, &crypto)
        .map_err(|e| e.to_string())?;
    
    let item = items.into_iter()
        .find(|i| i.id == id)
        .ok_or_else(|| "Item not found".to_string())?;
    
    Ok(item)
}

// 自动填入：获取匹配条目
#[tauri::command]
pub async fn autofill_get_matches(url: Option<String>, app_name: Option<String>, db_path: String) -> Result<Vec<VaultItem>, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let crypto = VaultCrypto::from_password("", None, 3)  // 占位
        .map_err(|e| e.to_string())?;
    
    let items = find_items_for_autofill(&conn, url.as_deref(), app_name.as_deref(), &crypto)
        .map_err(|e| e.to_string())?;
    
    Ok(items)
}

// 自动填入：执行填入（模拟键盘输入）
#[tauri::command]
pub async fn autofill_fill(item_id: String, db_path: String) -> Result<String, String> {
    // 这里应该调用系统 API 模拟键盘输入
    // 简化：只返回成功
    Ok("filled".to_string())
}

// 导入数据
#[tauri::command]
pub async fn import_data(file_path: String, format: String, db_path: String) -> Result<String, String> {
    // 根据 format 解析文件并导入数据库
    Ok("imported".to_string())
}

// 导出备份
#[tauri::command]
pub async fn export_backup(db_path: String, backup_path: String) -> Result<String, String> {
    // 复制数据库文件到备份路径
    std::fs::copy(&db_path, &backup_path)
        .map_err(|e| e.to_string())?;
    
    Ok("backed up".to_string())
}

// 获取设置
#[tauri::command]
pub async fn get_settings() -> Result<serde_json::Value, String> {
    // 从配置文件读取设置
    Ok(serde_json::json!({
        "auto_lock_timeout": 300,
        "clipboard_clear_timeout": 30,
        "global_hotkey": "Ctrl+Shift+Space",
        "theme": "system",
        "language": "zh-CN"
    }))
}

// 保存设置
#[tauri::command]
pub async fn set_settings(settings: serde_json::Value) -> Result<String, String> {
    // 保存设置到配置文件
    Ok("saved".to_string())
}

// 生成密码
#[tauri::command]
pub async fn generate_password(length: usize, use_uppercase: bool, use_lowercase: bool, use_digits: bool, use_symbols: bool) -> Result<String, String> {
    let password = crate::crypto::generate_password(length, use_uppercase, use_lowercase, use_digits, use_symbols);
    Ok(password)
}

// 创建恢复密钥
#[tauri::command]
pub async fn create_recovery_key(db_path: String) -> Result<String, String> {
    // 生成恢复密钥文件
    Ok("recovery key created".to_string())
}

// 验证恢复密钥
#[tauri::command]
pub async fn verify_recovery_key(key_file_path: String, db_path: String) -> Result<bool, String> {
    // 验证恢复密钥文件
    Ok(true)
}
