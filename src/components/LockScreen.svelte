// src/components/LockScreen.svelte
// 主密码输入界面（锁定状态）

<script lang="ts">
  import { invoke } from '@tauri-apps/api/primitives';
  import { isLocked } from '../stores/vault';
  
  let password = '';
  let error = '';
  let isFirstTime = false; // 是否首次使用（需要设置主密码）
  
  async function handleUnlock() {
    try {
      const result = await invoke('vault_unlock', { password, dbPath: '/tmp/localpass/vault.db' });
      if (result) {
        isLocked.set(false);
        error = '';
      }
    } catch (e) {
      error = '主密码错误，请重试';
    }
  }
  
  async function handleInit() {
    // 首次使用：设置主密码
    try {
      await invoke('vault_init', { password, dbPath: '/tmp/localpass/vault.db' });
      isLocked.set(false);
      error = '';
    } catch (e) {
      error = '初始化失败：' + e;
    }
  }
</script>

<div class="flex items-center justify-center h-screen bg-gray-100 dark:bg-gray-800">
  <div class="w-full max-w-md p-8 space-y-6 bg-white rounded-lg shadow-md dark:bg-gray-700">
    <div class="text-center">
      <h1 class="text-3xl font-bold text-gray-900 dark:text-white">LocalPass</h1>
      <p class="mt-2 text-sm text-gray-600 dark:text-gray-300">
        {isFirstTime ? '设置主密码以开始使用' : '输入主密码以解锁密码库'}
      </p>
    </div>
    
    <form on:submit|preventDefault={isFirstTime ? handleInit : handleUnlock} class="space-y-4">
      <div>
        <label for="password" class="sr-only">主密码</label>
        <input
          id="password"
          type="password"
          bind:value={password}
          placeholder="主密码"
          class="w-full px-4 py-2 border border-gray-300 rounded-md focus:ring-2 focus:ring-blue-500 focus:border-blue-500 dark:bg-gray-600 dark:border-gray-500 dark:text-white"
          required
        />
      </div>
      
      {#if error}
        <div class="p-3 text-sm text-red-700 bg-red-100 rounded-md dark:bg-red-200 dark:text-red-800">
          {error}
        </div>
      {/if}
      
      <button
        type="submit"
        class="w-full px-4 py-2 text-white bg-blue-600 rounded-md hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500 focus:ring-offset-2 disabled:opacity-50"
      >
        {isFirstTime ? '创建密码库' : '解锁'}
      </button>
    </form>
    
    {#if !isFirstTime}
      <div class="text-center">
        <button class="text-sm text-blue-600 hover:underline dark:text-blue-400">
          忘记主密码？使用恢复密钥
        </button>
      </div>
    {/if}
  </div>
</div>
