// src/App.svelte
// LocalPass 主应用组件

<script lang="ts">
  import { onMount } from 'svelte';
  import Header from './components/Header.svelte';
  import Sidebar from './components/Sidebar.svelte';
  import MainContent from './components/MainContent.svelte';
  import { isLocked } from './stores/vault';
  import LockScreen from './components/LockScreen.svelte';
  import { initTauri } from './lib/tauri';
  
  onMount(() => {
    // 初始化 Tauri API
    initTauri();
  });
</script>

<main class="flex h-screen w-screen overflow-hidden bg-gray-50 dark:bg-gray-900">
  {#if $isLocked}
    <LockScreen />
  {:else}
    <div class="flex w-full h-full">
      <Sidebar />
      <div class="flex-1 flex flex-col overflow-hidden">
        <Header />
        <MainContent />
      </div>
    </div>
  {/if}
</main>

<style global>
  @import './styles/global.css';
</style>
