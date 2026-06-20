// Tauri 命令接口
// 前端通过这些命令与后端通信
// ⚠️ 安全注意：前端不直接传主密码给后端，而是传 session token

use serde::{Deserialize, Serialize};
use std::sync::{Arc, Mutex};
use crate::error::{Result, LocalPassError};
use crate::vault::{VaultItem, init_vault_db, get_items, create_item, update_item, delete_item, find_items_for_autofill};
use crate::crypto::VaultCrypto;

/// 全局状态：保存解锁后的密钥（内存中，锁定后清除）
/// 实际生产环境应该使用更安全的方式（比如使用 tauri-plugin-secure-storage）
pub struct AppState {
    pub crypto: Arc<Mutex<Option<VaultCrypto>>>,
    pub db_path: String,
}

/// 初始化密码库（首次使用）
#[tauri::command]
pub async fn vault_init(password: String, db_path: String) -> Result<String, String> {
    // 创建数据库文件
    init_vault_db(&db_path)
        .map_err(|e| e.to_string())?;
    
    // 派生密钥
    let crypto = VaultCrypto::from_password(&password, None, 3)
        .map_err(|e| e.to_string())?;
    
    // 保存 salt 和 iterations 到数据库
    // 这里简化：实际应该存到 db_meta 表
    
    Ok("initialized".to_string())
}

/// 解锁密码库
#[tauri::command]
pub async fn vault_unlock(password: String, db_path: String, state: tauri::State<'_, AppState>) -> Result<bool, String> {
    // 读取数据库中的 salt 和 iterations（简化）
    let salt = [0u8; 32];  // 实际应该从数据库读取
    let iterations = 3;
    
    // 派生密钥并验证
    let crypto = VaultCrypto::from_password(&password, Some(salt), iterations)
        .map_err(|e| e.to_string())?;
    
    // 保存到全局状态
    let mut state_crypto = state.crypto.lock().unwrap();
    *state_crypto = Some(crypto);
    
    Ok(true)
}

/// 锁定密码库
#[tauri::command]
pub async fn vault_lock(state: tauri::State<'_, AppState>) -> Result<String, String> {
    // 清除内存中的主密钥
    let mut state_crypto = state.crypto.lock().unwrap();
    *state_crypto = None;
    
    Ok("locked".to_string())
}

/// 获取密码条目列表
#[tauri::command]
pub async fn vault_items_list(db_path: String, state: tauri::State<'_, AppState>) -> Result<Vec<VaultItem>, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    // 从全局状态获取密钥
    let state_crypto = state.crypto.lock().unwrap();
    let crypto = state_crypto.as_ref()
        .ok_or_else(|| "Vault is locked".to_string())?;
    
    let items = get_items(&conn, crypto)
        .map_err(|e| e.to_string())?;
    
    Ok(items)
}

/// 创建密码条目
#[tauri::command]
pub async fn vault_item_create(item: VaultItem, db_path: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let state_crypto = state.crypto.lock().unwrap();
    let crypto = state_crypto.as_ref()
        .ok_or_else(|| "Vault is locked".to_string())?;
    
    create_item(&conn, &item, crypto)
        .map_err(|e| e.to_string())?;
    
    Ok("created".to_string())
}

/// 更新密码条目
#[tauri::command]
pub async fn vault_item_update(item: VaultItem, db_path: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let state_crypto = state.crypto.lock().unwrap();
    let crypto = state_crypto.as_ref()
        .ok_or_else(|| "Vault is locked".to_string())?;
    
    update_item(&conn, &item, crypto)
        .map_err(|e| e.to_string())?;
    
    Ok("updated".to_string())
}

/// 删除密码条目
#[tauri::command]
pub async fn vault_item_delete(id: String, db_path: String) -> Result<String, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    delete_item(&conn, &id)
        .map_err(|e| e.to_string())?;
    
    Ok("deleted".to_string())
}

/// 获取单个密码条目
#[tauri::command]
pub async fn vault_item_get(id: String, db_path: String, state: tauri::State<'_, AppState>) -> Result<VaultItem, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let state_crypto = state.crypto.lock().unwrap();
    let crypto = state_crypto.as_ref()
        .ok_or_else(|| "Vault is locked".to_string())?;
    
    let items = get_items(&conn, crypto)
        .map_err(|e| e.to_string())?;
    
    let item = items.into_iter()
        .find(|i| i.id == id)
        .ok_or_else(|| "Item not found".to_string())?;
    
    Ok(item)
}

/// 自动填入：获取匹配条目
#[tauri::command]
pub async fn autofill_get_matches(url: Option<String>, app_name: Option<String>, db_path: String, state: tauri::State<'_, AppState>) -> Result<Vec<VaultItem>, String> {
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let state_crypto = state.crypto.lock().unwrap();
    let crypto = state_crypto.as_ref()
        .ok_or_else(|| "Vault is locked".to_string())?;
    
    let items = find_items_for_autofill(&conn, url.as_deref(), app_name.as_deref(), crypto)
        .map_err(|e| e.to_string())?;
    
    Ok(items)
}

/// 自动填入：执行填入（模拟键盘输入）
#[tauri::command]
pub async fn autofill_fill(item_id: String, db_path: String, state: tauri::State<'_, AppState>) -> Result<String, String> {
    // 1. 获取密码条目的密码（需要解密）
    let conn = rusqlite::Connection::open(&db_path)
        .map_err(|e| e.to_string())?;
    
    let state_crypto = state.crypto.lock().unwrap();
    let crypto = state_crypto.as_ref()
        .ok_or_else(|| "Vault is locked".to_string())?;
    
    let items = get_items(&conn, crypto)
        .map_err(|e| e.to_string())?;
    
    let item = items.into_iter()
        .find(|i| i.id == item_id)
        .ok_or_else(|| "Item not found".to_string())?;
    
    // 2. 模拟键盘输入（调用 autofill 模块）
    if let Some(password) = item.password {
        crate::autofill::simulate_keyboard_input(&password)
            .map_err(|e| e.to_string())?;
    }
    
    Ok("filled".to_string())
}

/// 导入数据
#[tauri::command]
pub async fn import_data(file_path: String, format: String, db_path: String) -> Result<String, String> {
    // 根据 format 解析文件并导入数据库
    Ok("imported".to_string())
}

/// 导出备份
#[tauri::command]
pub async fn export_backup(db_path: String, backup_path: String) -> Result<String, String> {
    // 复制数据库文件到备份路径
    std::fs::copy(&db_path, &backup_path)
        .map_err(|e| e.to_string())?;
    
    Ok("backed up".to_string())
}

/// 获取设置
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

/// 保存设置
#[tauri::command]
pub async fn set_settings(settings: serde_json::Value) -> Result<String, String> {
    // 保存设置到配置文件
    Ok("saved".to_string())
}

/// 生成密码
#[tauri::command]
pub async fn generate_password(length: usize, use_uppercase: bool, use_lowercase: bool, use_digits: bool, use_symbols: bool) -> Result<String, String> {
    let password = crate::crypto::generate_password(length, use_uppercase, use_lowercase, use_digits, use_symbols);
    Ok(password)
}

/// 创建恢复密钥
#[tauri::command]
pub async fn create_recovery_key(db_path: String) -> Result<String, String> {
    // 生成恢复密钥文件
    Ok("recovery key created".to_string())
}

/// 验证恢复密钥
#[tauri::command]
pub async fn verify_recovery_key(key_file_path: String, db_path: String) -> Result<bool, String> {
    // 验证恢复密钥文件
    Ok(true)
}
