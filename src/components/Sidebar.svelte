// src/components/Sidebar.svelte
// 侧边栏导航

<script lang="ts">
  import { createEventDispatcher } from 'svelte';
  import { selectedCategory } from '../stores/vault';
  
  const categories = [
    { id: 'all', name: '全部条目', icon: 'all' },
    { id: 'login', name: '登录', icon: 'login' },
    { id: 'card', name: '信用卡', icon: 'card' },
    { id: 'note', name: '笔记', icon: 'note' },
    { id: 'identity', name: '身份信息', icon: 'identity' },
    { id: 'trash', name: '回收站', icon: 'trash' },
  ];
  
  function handleCategoryClick(categoryId: string) {
    selectedCategory.set(categoryId);
  }
</script>

<aside class="w-56 h-full bg-white border-r border-gray-200 dark:bg-gray-800 dark:border-gray-700 overflow-y-auto">
  <div class="p-4">
    <!-- 添加新条目按钮 -->
    <button
      on:click={() => console.log('Add new item')}
      class="w-full px-4 py-2 mb-4 text-white bg-blue-600 rounded-md hover:bg-blue-700 focus:outline-none focus:ring-2 focus:ring-blue-500"
    >
      + 添加新条目
    </button>
    
    <!-- 分类列表 -->
    <nav class="space-y-1">
      {#each categories as category (category.id)}
        <button
          on:click={() => handleCategoryClick(category.id)}
          class="w-full flex items-center px-3 py-2 text-sm font-medium text-gray-700 rounded-md hover:bg-gray-100 dark:text-gray-200 dark:hover:bg-gray-700"
          class:bg-blue-50={$selectedCategory === category.id}
          class:text-blue-700={$selectedCategory === category.id}
        >
          {category.name}
        </button>
      {/each}
    </nav>
  </div>
</aside>
