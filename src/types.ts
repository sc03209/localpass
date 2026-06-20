// src/types.ts
// LocalPass 类型定义

export interface VaultItem {
  id: string;
  title: string;
  category: 'login' | 'card' | 'note' | 'identity';
  url?: string;
  username?: string;
  password?: string;  // 解密后的明文，不在前端长期保存
  notes?: string;
  custom_fields?: Record<string, any>;
  created_at: number;
  updated_at: number;
  deleted: boolean;
}

export interface VaultSettings {
  auto_lock_timeout: number;  // 秒
  clipboard_clear_timeout: number;  // 秒
  global_hotkey: string;
  theme: 'light' | 'dark' | 'system';
  language: string;
  enable_browser_autofill: boolean;
  enable_desktop_autofill: boolean;
}

export interface ImportResult {
  success_count: number;
  failed_count: number;
  errors: string[];
}

export interface AutofillMatch {
  item: VaultItem;
  match_score: number;  // 匹配分数，用于排序
  last_used?: number;  // 上次使用时间
}

export interface RecoveryKeyInfo {
  key_hash: string;
  database_uuid: string;
  created_at: number;
}

// Tauri 命令参数类型
export interface VaultInitParams {
  password: string;
  db_path: string;
}

export interface VaultUnlockParams {
  password: string;
  db_path: string;
}

export interface CreateItemParams {
  item: VaultItem;
  db_path: string;
}

export interface UpdateItemParams {
  item: VaultItem;
  db_path: string;
}

export interface DeleteItemParams {
  id: string;
  db_path: string;
}

export interface GeneratePasswordParams {
  length: number;
  use_uppercase: boolean;
  use_lowercase: boolean;
  use_digits: boolean;
  use_symbols: boolean;
}
