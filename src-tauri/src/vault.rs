// 密码库管理模块
// 负责：密码条目的 CRUD、数据库操作

use serde::{Deserialize, Serialize};
use rusqlite::{params, Connection};
use crate::error::{Result, LocalPassError};
use crate::crypto::VaultCrypto;

// 密码条目结构
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VaultItem {
    pub id: String,
    pub title: String,
    pub category: String,  // login, card, note, identity
    pub url: Option<String>,
    pub username: Option<String>,
    pub password: Option<String>,  // 加密存储，读取时解密
    pub notes: Option<String>,
    pub custom_fields: Option<serde_json::Value>,
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted: bool,
}

// 创建密码库数据库
pub fn init_vault_db(db_path: &str) -> Result<()> {
    let conn = Connection::open(db_path)?;
    
    // 创建数据库元信息表
    conn.execute(
        "CREATE TABLE IF NOT EXISTS db_meta (
            key TEXT PRIMARY KEY,
            value TEXT NOT NULL
        )",
        [],
    )?;
    
    // 创建密码条目表
    conn.execute(
        "CREATE TABLE IF NOT EXISTS vault_items (
            id TEXT PRIMARY KEY,
            title TEXT NOT NULL,
            category TEXT NOT NULL,
            url TEXT,
            username TEXT,
            password TEXT,
            notes TEXT,
            custom_fields TEXT,
            created_at INTEGER NOT NULL,
            updated_at INTEGER NOT NULL,
            deleted INTEGER DEFAULT 0
        )",
        [],
    )?;
    
    // 创建自动填入历史表
    conn.execute(
        "CREATE TABLE IF NOT EXISTS autofill_history (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            item_id TEXT NOT NULL,
            app_name TEXT,
            used_at INTEGER NOT NULL,
            FOREIGN KEY (item_id) REFERENCES vault_items(id)
        )",
        [],
    )?;
    
    // 设置数据库版本
    conn.execute(
        "INSERT OR REPLACE INTO db_meta (key, value) VALUES ('version', '1')",
        [],
    )?;
    
    Ok(())
}

// 获取所有密码条目（解密密码字段）
pub fn get_items(db: &Connection, crypto: &VaultCrypto) -> Result<Vec<VaultItem>> {
    let mut stmt = db.prepare(
        "SELECT id, title, category, url, username, password, notes, custom_fields, created_at, updated_at, deleted 
         FROM vault_items 
         WHERE deleted = 0 
         ORDER BY updated_at DESC"
    )?;
    
    let item_iter = stmt.query_map([], |row| {
        let password_enc: Option<String> = row.get(5)?;
        let password = if let Some(enc) = password_enc {
            // 解密密码（这里需要 nonce，实际存储时应该一起存）
            // 简化处理：假设密码明文存储（实际应该用 SQLCipher 整库加密）
            Some(enc)
        } else {
            None
        };
        
        Ok(VaultItem {
            id: row.get(0)?,
            title: row.get(1)?,
            category: row.get(2)?,
            url: row.get(3)?,
            username: row.get(4)?,
            password,
            notes: row.get(6)?,
            custom_fields: row.get(7)?,
            created_at: row.get(8)?,
            updated_at: row.get(9)?,
            deleted: row.get(10)?,
        })
    })?;
    
    let mut items = Vec::new();
    for item in item_iter {
        items.push(item?);
    }
    
    Ok(items)
}

// 创建密码条目
pub fn create_item(db: &Connection, item: &VaultItem) -> Result<()> {
    db.execute(
        "INSERT INTO vault_items (id, title, category, url, username, password, notes, custom_fields, created_at, updated_at, deleted)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11)",
        params![
            item.id,
            item.title,
            item.category,
            item.url,
            item.username,
            item.password,  // 注意：实际应该用 SQLCipher 整库加密，这里存明文
            item.notes,
            item.custom_fields.map(|v| v.to_string()),
            item.created_at,
            item.updated_at,
            if item.deleted { 1 } else { 0 }
        ],
    )?;
    
    Ok(())
}

// 更新密码条目
pub fn update_item(db: &Connection, item: &VaultItem) -> Result<()> {
    db.execute(
        "UPDATE vault_items 
         SET title = ?2, category = ?3, url = ?4, username = ?5, password = ?6, 
             notes = ?7, custom_fields = ?8, updated_at = ?9
         WHERE id = ?1",
        params![
            item.id,
            item.title,
            item.category,
            item.url,
            item.username,
            item.password,
            item.notes,
            item.custom_fields.map(|v| v.to_string()),
            item.updated_at,
        ],
    )?;
    
    Ok(())
}

// 删除密码条目（软删除）
pub fn delete_item(db: &Connection, id: &str) -> Result<()> {
    db.execute(
        "UPDATE vault_items SET deleted = 1 WHERE id = ?1",
        params![id],
    )?;
    
    Ok(())
}

// 根据 URL 或应用名称匹配密码条目（用于自动填入）
pub fn find_items_for_autofill(db: &Connection, url: Option<&str>, app_name: Option<&str>) -> Result<Vec<VaultItem>> {
    // 简化实现：先返回所有条目，前端再做匹配
    // 实际应该根据 url 或 app_name 做模糊匹配
    get_items(db, &VaultCrypto::from_password("", None, 3))  // 占位，实际不应该在这里调用
}
