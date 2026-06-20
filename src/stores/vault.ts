// src/stores/vault.ts
// 密码库状态管理

import { writable, derived, get } from 'svelte/store';
import type { VaultItem } from '../types';

// 锁定状态
export const isLocked = writable(true);

// 密码条目列表
export const vaultItems = writable<VaultItem[]>([]);

// 当前选中的条目
export const selectedItem = writable<VaultItem | null>(null);

// 搜索关键词
export const searchKeyword = writable('');

// 过滤后的条目列表
export const filteredItems = derived(
  [vaultItems, searchKeyword],
  ([$vaultItems, $searchKeyword]) => {
    if (!$searchKeyword) return $vaultItems;
    const keyword = $searchKeyword.toLowerCase();
    return $vaultItems.filter(item =>
      item.title.toLowerCase().includes(keyword) ||
      item.username?.toLowerCase().includes(keyword) ||
      item.url?.toLowerCase().includes(keyword)
    );
  }
);

// 加载密码条目
export async function loadVaultItems(dbPath: string) {
  try {
    const items = await invoke('vault_items_list', { dbPath });
    vaultItems.set(items as VaultItem[]);
  } catch (e) {
    console.error('Failed to load vault items:', e);
  }
}

// 创建密码条目
export async function createVaultItem(item: VaultItem, dbPath: string) {
  try {
    await invoke('vault_item_create', { item, dbPath });
    await loadVaultItems(dbPath);
  } catch (e) {
    console.error('Failed to create vault item:', e);
    throw e;
  }
}

// 更新密码条目
export async function updateVaultItem(item: VaultItem, dbPath: string) {
  try {
    await invoke('vault_item_update', { item, dbPath });
    await loadVaultItems(dbPath);
  } catch (e) {
    console.error('Failed to update vault item:', e);
    throw e;
  }
}

// 删除密码条目
export async function deleteVaultItem(id: string, dbPath: string) {
  try {
    await invoke('vault_item_delete', { id, dbPath });
    await loadVaultItems(dbPath);
  } catch (e) {
    console.error('Failed to delete vault item:', e);
    throw e;
  }
}
