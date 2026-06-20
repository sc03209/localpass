// svelte.config.js
import { vitePreprocess } from '@sveltejs/vite-plugin-svelte';

export default {
  // 启用 Svelte 4 的 runes 模式（可选）
  compilerOptions: {
    // runes: true, // 如果需要使用 Svelte 5 的 runes
  },
  preprocess: vitePreprocess(),
};
