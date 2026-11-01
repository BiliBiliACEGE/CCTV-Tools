/** 全局应用状态：环境自检、关于面板。 */

import { defineStore } from 'pinia';
import { ref } from 'vue';

import { api, toError } from '@/lib/api';
import type { EnvInfo } from '@/lib/types';
import { useDownloadStore } from './download';

export const useAppStore = defineStore('app', () => {
  const env = ref<EnvInfo | null>(null);
  const aboutVisible = ref(false);

  function openAbout() {
    aboutVisible.value = true;
  }
  function closeAbout() {
    aboutVisible.value = false;
  }

  /** 环境自检：ffmpeg / 浏览器 / 默认输出目录。 */
  async function initEnv(): Promise<void> {
    const download = useDownloadStore();
    try {
      const info = await api.envInfo();
      env.value = info;
      if (info.defaultOutput) download.outputDir = info.defaultOutput;
      download.pushLog('info', `ffmpeg：${info.ffmpeg || '未检测到（将保存为 .ts）'}`);
      download.pushLog('info', `高清通道浏览器：${info.browser || '未检测到（Edge / Chrome 都没有）'}`);
    } catch (exc) {
      download.pushLog('error', `环境自检失败：${toError(exc).message}`);
    }
  }

  /** 只刷新浏览器探测结果（自定义浏览器后更新显示，不重置输出目录、不刷日志）。 */
  async function refreshBrowser(): Promise<void> {
    try {
      const info = await api.envInfo();
      if (env.value) env.value.browser = info.browser;
      else env.value = info;
    } catch {
      // 显示刷新失败可忽略
    }
  }

  return { env, aboutVisible, openAbout, closeAbout, initEnv, refreshBrowser };
});
