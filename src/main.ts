// src/main.ts
// LocalPass 前端主入口

import './styles/global.css';
import App from './App.svelte';
import { mount } from 'svelte';

const app = mount(App, {
  target: document.getElementById('app')!,
});

export default app;
