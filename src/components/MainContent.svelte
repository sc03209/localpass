// src/components/MainContent.svelte
// 主内容区：显示密码条目列表

<script lang="ts">
  import { filteredItems, vaultItems } from '../stores/vault';
  import type { VaultItem } from '../types';
  import { invoke } from '@tauri-apps/api/primitives';
  
  let showItemDetail = false;
  let currentItem: VaultItem | null = null;
  
  function handleItemClick(item: VaultItem) {
    currentItem = item;
    showItemDetail = true;
  }
  
  function handleAddNew() {
    currentItem = null;
    showItemDetail = true;
  }
  
  function handleDelete(id: string) {
    if (confirm('确定要删除这条密码吗？')) {
      invoke('vault_item_delete', { id, dbPath: '/tmp/localpass/vault.db' })
        .then(() => {
          vaultItems.update(items => items.filter(i => i.id !== id));
          showItemDetail = false;
        })
        .catch(e => console.error('Delete failed:', e));
    }
  }
</script>

<main class="flex-1 overflow-y-auto p-6 bg-gray-50 dark:bg-gray-900">
  {#if showItemDetail}
    <!-- 条目详情/编辑 -->
    <div class="max-w-2xl mx-auto">
      <div class="flex items-center justify-between mb-6">
        <button
          on:click={() => showItemDetail = false}
          class="text-sm text-blue-600 hover:underline dark:text-blue-400"
        >
          ← 返回列表
        </button>
        {#if currentItem}
          <button
            on:click={() => handleDelete(currentItem!.id)}
            class="text-sm text-red-600 hover:underline dark:text-red-400"
          >
            删除
          </button>
        {/if}
      </div>
      
      <div class="p-6 bg-white rounded-lg shadow dark:bg-gray-800">
        <h2 class="mb-4 text-xl font-bold text-gray-900 dark:text-white">
          {currentItem ? '编辑条目' : '添加新条目'}
        </h2>
        
        <form class="space-y-4">
          <div>
            <label class="block mb-1 text-sm font-medium text-gray-700 dark:text-gray-300">标题</label>
            <input
              type="text"
              placeholder="例如：GitHub"
              class="w-full px-3 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600 dark:text-white"
            />
          </div>
          
          <div>
            <label class="block mb-1 text-sm font-medium text-gray-700 dark:text-gray-300">网址</label>
            <input
              type="url"
              placeholder="https://github.com"
              class="w-full px-3 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600 dark:text-white"
            />
          </div>
          
          <div>
            <label class="block mb-1 text-sm font-medium text-gray-700 dark:text-gray-300">用户名</label>
            <input
              type="text"
              placeholder="用户名或邮箱"
              class="w-full px-3 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600 dark:text-white"
            />
          </div>
          
          <div>
            <label class="block mb-1 text-sm font-medium text-gray-700 dark:text-gray-300">密码</label>
            <div class="flex space-x-2">
              <input
                type="password"
                placeholder="密码"
                class="flex-1 px-3 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 dark:bg-gray-700 dark:border-gray-600 dark:text-white"
              />
              <button
                type="button"
                class="px-3 py-2 text-sm bg-gray-100 border border-gray-300 rounded-md hover:bg-gray-200 dark:bg-gray-600 dark:border-gray-500 dark:text-white"
              >
                生成
              </button>
            </div>
          </div>
          
          <div class="flex justify-end space-x-2">
            <button
              type="button"
              on:click={() => showItemDetail = false}
              class="px-4 py-2 text-sm border border-gray-300 rounded-md hover:bg-gray-100 dark:border-gray-600 dark:hover:bg-gray-700"
            >
              取消
            </button>
            <button
              type="submit"
              class="px-4 py-2 text-sm text-white bg-blue-600 rounded-md hover:bg-blue-700"
            >
              保存
            </button>
          </div>
        </form>
      </div>
    </div>
  {:else}
    <!-- 条目列表 -->
    <div class="mb-6">
      <h2 class="text-2xl font-bold text-gray-900 dark:text-white">密码库</h2>
      <p class="mt-1 text-sm text-gray-600 dark:text-gray-400">
        共 {$vaultItems.length} 条记录
      </p>
    </div>
    
    {#if $filteredItems.length === 0}
      <div class="py-12 text-center">
        <p class="text-gray-500 dark:text-gray-400">暂无密码条目</p>
        <button
          on:click={handleAddNew}
          class="mt-4 text-sm text-blue-600 hover:underline dark:text-blue-400"
        >
          添加第一条密码
        </button>
      </div>
    {:else}
      <div class="grid gap-4 md:grid-cols-2 lg:grid-cols-3">
        {#each $filteredItems as item (item.id)}
          <button
            on:click={() => handleItemClick(item)}
            class="p-4 text-left bg-white rounded-lg border border-gray-200 hover:shadow-md dark:bg-gray-800 dark:border-gray-700"
          >
            <h3 class="font-medium text-gray-900 dark:text-white">{item.title}</h3>
            {#if item.username}
              <p class="mt-1 text-sm text-gray-600 dark:text-gray-400">{item.username}</p>
            {/if}
            {#if item.url}
              <p class="mt-1 text-xs text-gray-500 dark:text-gray-500">{item.url}</p>
            {/if}
          </button>
        {/each}
      </div>
    {/if}
  {/if}
</main>
