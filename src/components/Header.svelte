// src/components/Header.svelte
// 顶部导航栏

<script lang="ts">
  import { invoke } from '@tauri-apps/api/primitives';
  import { searchKeyword } from '../stores/vault';
  import { getSettings } from '../lib/tauri';
  
  let showSettings = false;
  
  function handleSearch(event: Event) {
    const input = event.target as HTMLInputElement;
    searchKeyword.set(input.value);
  }
  
  async function handleLock() {
    try {
      await invoke('vault_lock');
      // 这里应该更新 stores/isLocked
    } catch (e) {
      console.error('Failed to lock:', e);
    }
  }
</script>

<header class="flex items-center justify-between h-14 px-4 bg-white border-b border-gray-200 dark:bg-gray-800 dark:border-gray-700">
  <!-- 搜索框 -->
  <div class="flex-1 max-w-md">
    <div class="relative">
      <div class="absolute inset-y-0 left-0 flex items-center pl-3 pointer-events-none">
        <svg class="w-5 h-5 text-gray-400" fill="none" stroke="currentColor" viewBox="0 0 24 24">
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M21 21l-6-6m2-5a7 7 0 11-14 0 7 7 0 0114 0z" />
        </svg>
      </div>
      <input
        type="search"
        placeholder="搜索密码..."
        on:input={handleSearch}
        class="w-full py-2 pl-10 pr-4 text-sm bg-gray-100 border border-transparent rounded-md focus:bg-white focus:border-blue-500 focus:ring-1 focus:ring-blue-500 dark:bg-gray-700 dark:focus:bg-gray-600 dark:text-white"
      />
    </div>
  </div>
  
  <!-- 右侧按钮 -->
  <div class="flex items-center space-x-2">
    <!-- 自动填入按钮 -->
    <button
      on:click={() => console.log('Autofill')}
      class="p-2 text-gray-600 hover:bg-gray-100 rounded-md dark:text-gray-300 dark:hover:bg-gray-700"
      title="自动填入（Ctrl+Shift+Space）"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M9 5H7a2 2 0 00-2 2v12a2 2 0 002 2h10a2 2 0 002-2V7a2 2 0 00-2-2h-2M9 5a2 2 0 002 2h2a2 2 0 002-2M9 5a2 2 0 012-2h2a2 2 0 012 2m-6 9l2 2 4-4" />
      </svg>
    </button>
    
    <!-- 设置按钮 -->
    <button
      on:click={() => showSettings = !showSettings}
      class="p-2 text-gray-600 hover:bg-gray-100 rounded-md dark:text-gray-300 dark:hover:bg-gray-700"
      title="设置"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M10.325 4.317c.132-1.403.646-2.335 1.857-4.86.335-.066.658-.034.952.034.306.068.54.226.678.454.117.203.265.348.428.43.908.18 1.853.222 2.087.166.723-.255 1.083-.036 1.28.184.195.468.28.762.295 1.03.157.592.18 1.102.107 1.563-.94.257-1.528.893-1.37 1.563.157.46.138.913-.107 1.28-.184.34-.227.637-.035.93.157.291.128.636.295.93.458.292.792.555 1.028.938.676 1.583 1.563 2.087z" />
          <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M15 12a3 3 0 11-6 0 3 3 0 016 0z" />
        </svg>
      </svg>
    </button>
    
    <!-- 锁定按钮 -->
    <button
      on:click={handleLock}
      class="p-2 text-gray-600 hover:bg-gray-100 rounded-md dark:text-gray-300 dark:hover:bg-gray-700"
      title="锁定（Lock）"
    >
      <svg class="w-5 h-5" fill="none" stroke="currentColor" viewBox="0 0 24 24">
        <path stroke-linecap="round" stroke-linejoin="round" stroke-width="2" d="M12 15v2m-6 4h12a2 2 0 002-2v-6a2 2 0 00-2-2H6a2 2 0 00-2 2v6a2 2 0 002 2zm10-10V7a4 4 0 00-8 0v4h8z" />
      </svg>
    </button>
  </div>
</header>
