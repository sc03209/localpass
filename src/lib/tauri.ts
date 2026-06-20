// src/lib/tauri.ts
// Tauri API 封装

import { invoke } from '@tauri-apps/api/primitives';

// 初始化 Tauri API
export function initTauri() {
  // 这里可以做一些初始化工作
  console.log('Tauri API initialized');
}

// 密码库管理
export async function vaultInit(password: string, dbPath: string): Promise<string> {
  return invoke('vault_init', { password, dbPath });
}

export async function vaultUnlock(password: string, dbPath: string): Promise<boolean> {
  return invoke('vault_unlock', { password, dbPath });
}

export async function vaultLock(): Promise<string> {
  return invoke('vault_lock');
}

export async function vaultItemsList(dbPath: string): Promise<any[]> {
  return invoke('vault_items_list', { dbPath });
}

export async function vaultItemCreate(item: any, dbPath: string): Promise<string> {
  return invoke('vault_item_create', { item, dbPath });
}

export async function vaultItemUpdate(item: any, dbPath: string): Promise<string> {
  return invoke('vault_item_update', { item, dbPath });
}

export async function vaultItemDelete(id: string, dbPath: string): Promise<string> {
  return invoke('vault_item_delete', { id, dbPath });
}

// 自动填入
export async function autofillGetMatches(url?: string, appName?: string, dbPath?: string): Promise<any[]> {
  return invoke('autofill_get_matches', { url, appName, dbPath });
}

export async function autofillFill(itemId: string, dbPath: string): Promise<string> {
  return invoke('autofill_fill', { itemId, dbPath });
}

// 设置
export async function getSettings(): Promise<any> {
  return invoke('get_settings');
}

export async function setSettings(settings: any): Promise<string> {
  return invoke('set_settings', { settings });
}

// 密码生成
export async function generatePassword(
  length: number = 16,
  useUppercase: boolean = true,
  useLowercase: boolean = true,
  useDigits: boolean = true,
  useSymbols: boolean = true
): Promise<string> {
  return invoke('generate_password', { length, useUppercase, useLowercase, useDigits, useSymbols });
}

// 恢复密钥
export async function createRecoveryKey(dbPath: string): Promise<string> {
  return invoke('create_recovery_key', { dbPath });
}

export async function verifyRecoveryKey(keyFilePath: string, dbPath: string): Promise<boolean> {
  return invoke('verify_recovery_key', { keyFilePath, dbPath });
}
