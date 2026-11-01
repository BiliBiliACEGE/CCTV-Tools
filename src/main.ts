/** 应用入口：挂载 Vue、注册 Pinia / Router、订阅下载事件。 */

import { createApp } from 'vue';
import { createPinia } from 'pinia';

import App from './App.vue';
import router from './router';
import { installShellHardening } from './lib/harden';

import './styles/tokens.css';
import './styles/base.css';
import './styles/transitions.css';
import './styles/workspace.css';

// 打包产物里关掉右键菜单与开发者工具快捷键（开发模式自动跳过）
installShellHardening();

const app = createApp(App);
app.use(createPinia());
app.use(router);
app.mount('#app');
