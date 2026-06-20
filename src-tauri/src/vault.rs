// 密码库管理模块
// 负责：密码条目的 CRUD、数据库操作

use serde::{Deserialize, Serialize};
use rusqlite::{params, Connection, Result as SqlResult};
use crate::error::{Result, LocalPassError};
use crate::crypto::VaultCrypto;

// 密码条目结构（数据库存储格式）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VaultItemDb {
    pub id: String,
    pub title: String,
    pub category: String,  // login, card, note, identity
    pub url: Option<String>,
    pub username_enc: Option<Vec<u8>>,  // 加密后的用户名
    pub password_enc: Option<Vec<u8>>,  // 加密后的密码
    pub notes_enc: Option<Vec<u8>>,  // 加密后的备注
    pub nonce: Vec<u8>,  // 加密使用的 nonce
    pub custom_fields: Option<String>,  // JSON 字符串（暂不加密）
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted: i32,
}

// 密码条目结构（前端使用格式，密码已解密）
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct VaultItem {
    pub id: String,
    pub title: String,
    pub category: String,
    pub url: Option<String>,
    pub username: Option<String>,  // 解密后的用户名
    pub password: Option<String>,  // 解密后的密码（不在前端长期保存）
    pub notes: Option<String>,  // 解密后的备注
    pub custom_fields: Option<serde_json::Value>,
    pub created_at: i64,
    pub updated_at: i64,
    pub deleted: bool,
}

impl VaultItemDb {
    /// 从前端格式转换为数据库格式（加密）
    pub fn from_vault_item(item: &VaultItem, crypto: &VaultCrypto) -> Result<Self> {
        let (username_enc, password_enc, notes_enc, nonce_bytes) = crypto.encrypt_item_fields(
            item.username.as_deref(),
            item.password.as_deref(),
            item.notes.as_deref(),
        )?;
        
        Ok(Self {
            id: item.id.clone(),
            title: item.title.clone(),
            category: item.category.clone(),
            url: item.url.clone(),
            username_enc: username_enc,
            password_enc: password_enc,
            notes_enc: notes_enc,
            nonce: nonce_bytes.to_vec(),
            custom_fields: item.custom_fields.as_ref().map(|v| v.to_string()),
            created_at: item.created_at,
            updated_at: item.updated_at,
            deleted: if item.deleted { 1 } else { 0 },
        })
    }
    
    /// 从数据库格式转换为前端格式（解密）
    pub fn to_vault_item(&self, crypto: &VaultCrypto) -> Result<VaultItem> {
        let username = if let Some(enc) = &self.username_enc {
            let decrypted = crypto.decrypt(enc, &self.nonce.clone().try_into().unwrap_or([0; 12]))?;
            String::from_utf8(decrypted).ok()
        } else {
            None
        };
        
        let password = if let Some(enc) = &self.password_enc {
            let decrypted = crypto.decrypt(enc, &self.nonce.clone().try_into().unwrap_or([0; 12]))?;
            String::from_utf8(decrypted).ok()
        } else {
            None
        };
        
        let notes = if let Some(enc) = &self.notes_enc {
            let decrypted = crypto.decrypt(enc, &self.nonce.clone().try_into().unwrap_or([0; 12]))?;
            String::from_utf8(decrypted).ok()
        } else {
            None
        };
        
        Ok(VaultItem {
            id: self.id.clone(),
            title: self.title.clone(),
            category: self.category.clone(),
            url: self.url.clone(),
            username,
            password,
            notes,
            custom_fields: self.custom_fields.as_ref().and_then(|s| serde_json::from_str(s).ok()),
            created_at: self.created_at,
            updated_at: self.updated_at,
            deleted: self.deleted == 1,
        })
    }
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
            username_enc BLOB,
            password_enc BLOB,
            notes_enc BLOB,
            nonce BLOB NOT NULL,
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
    
    // 设置 salt 和 iterations
    use crate::crypto::{generate_salt, generate_nonce};
    let salt = generate_salt();
    let iterations = 3;  // 默认 3 轮（可根据设备性能调整）
    conn.execute(
        "INSERT OR REPLACE INTO db_meta (key, value) VALUES 
         ('salt', ?1),
         ('iterations', ?2)",
        params![hex::encode(salt), iterations.to_string()],
    )?;
    
    Ok(())
}

// 获取所有密码条目（解密）
pub fn get_items(db: &Connection, crypto: &VaultCrypto) -> Result<Vec<VaultItem>> {
    let mut stmt = db.prepare(
        "SELECT id, title, category, url, username_enc, password_enc, notes_enc, nonce, custom_fields, created_at, updated_at, deleted 
         FROM vault_items 
         WHERE deleted = 0 
         ORDER BY updated_at DESC"
    )?;
    
    let item_iter = stmt.query_map([], |row| {
        Ok(VaultItemDb {
            id: row.get(0)?,
            title: row.get(1)?,
            category: row.get(2)?,
            url: row.get(3)?,
            username_enc: row.get(4)?,
            password_enc: row.get(5)?,
            notes_enc: row.get(6)?,
            nonce: row.get(7)?,
            custom_fields: row.get(8)?,
            created_at: row.get(9)?,
            updated_at: row.get(10)?,
            deleted: row.get(11)?,
        })
    })?;
    
    let mut items = Vec::new();
    for item_db in item_iter {
        let item_db = item_db?;
        let item = item_db.to_vault_item(crypto)?;
        items.push(item);
    }
    
    Ok(items)
}

// 创建密码条目
pub fn create_item(db: &Connection, item: &VaultItem, crypto: &VaultCrypto) -> Result<()> {
    let item_db = VaultItemDb::from_vault_item(item, crypto)?;
    
    db.execute(
        "INSERT INTO vault_items (id, title, category, url, username_enc, password_enc, notes_enc, nonce, custom_fields, created_at, updated_at, deleted)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            item_db.id,
            item_db.title,
            item_db.category,
            item_db.url,
            item_db.username_enc,
            item_db.password_enc,
            item_db.notes_enc,
            item_db.nonce,
            item_db.custom_fields,
            item_db.created_at,
            item_db.updated_at,
            item_db.deleted,
        ],
    )?;
    
    Ok(())
}

// 更新密码条目
pub fn update_item(db: &Connection, item: &VaultItem, crypto: &VaultCrypto) -> Result<()> {
    let item_db = VaultItemDb::from_vault_item(item, crypto)?;
    
    db.execute(
        "UPDATE vault_items 
         SET title = ?2, category = ?3, url = ?4, username_enc = ?5, password_enc = ?6, 
             notes_enc = ?7, nonce = ?8, custom_fields = ?9, updated_at = ?10
         WHERE id = ?1",
        params![
            item_db.id,
            item_db.title,
            item_db.category,
            item_db.url,
            item_db.username_enc,
            item_db.password_enc,
            item_db.notes_enc,
            item_db.nonce,
            item_db.custom_fields,
            item_db.updated_at,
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
pub fn find_items_for_autofill(db: &Connection, url: Option<&str>, _app_name: Option<&str>, crypto: &VaultCrypto) -> Result<Vec<VaultItem>> {
    // 简化实现：先返回所有条目，实际应该根据 url 做模糊匹配
    let mut items = get_items(db, crypto)?;
    
    // 根据 URL 匹配排序
    if let Some(url) = url {
        items.sort_by(|a, b| {
            let a_score = if let Some(u) = &a.url {
                if url.contains(u) || u.contains(url) { 10 } else { 0 }
            } else { 0 };
            let b_score = if let Some(u) = &b.url {
                if url.contains(u) || u.contains(url) { 10 } else { 0 }
            } else { 0 };
            b_score.cmp(&a_score)
        });
    }
    
    Ok(items)
}

// 获取数据库元数据（salt, iterations）
pub fn get_db_meta(db: &Connection, key: &str) -> Result<String> {
    let result: SqlResult<String> = db.query_row(
        "SELECT value FROM db_meta WHERE key = ?1",
        params![key],
        |row| row.get(0),
    );
    
    match result {
        Ok(value) => Ok(value),
        Err(rusqlite::Error::QueryReturnedNoRows) => Err(LocalPassError::DatabaseCorrupted),
        Err(e) => Err(LocalPassError::DatabaseError(e)),
    }
}
