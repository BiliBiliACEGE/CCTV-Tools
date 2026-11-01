/** 下载任务与日志：通道 / 并发 / 输出目录 / 进度 / 事件订阅。 */

import { defineStore } from 'pinia';
import { ref } from 'vue';
import { useStorage } from '@vueuse/core';
import { open as openDialog } from '@tauri-apps/plugin-dialog';
import type { UnlistenFn } from '@tauri-apps/api/event';

import { api, events, toError } from '@/lib/api';
import type { DownloadChannel, Episode, TaskLog } from '@/lib/types';
import { useSourceStore } from './source';

export const useDownloadStore = defineStore('download', () => {
  const channel = ref<DownloadChannel>('standard');
  const outputDir = ref('');
  const workers = ref(8);
  const hdSeconds = ref(0);

  const busy = ref(false);
  const status = ref('');
  const percent = ref(0);
  const logs = ref<TaskLog[]>([]);
  /** 用户自定义高清浏览器路径（空 = 自动探测），重启后保留。 */
  const hdBrowser = useStorage('cctv-hd-browser', '');

  function pushLog(level: TaskLog['level'], message: string) {
    logs.value = [...logs.value.slice(-300), { level, message }];
  }

  function clearLogs() {
    logs.value = [];
  }

  /** 订阅后端事件。返回取消订阅函数。 */
  async function initEvents(): Promise<() => void> {
    const source = useSourceStore();
    const unlisteners: UnlistenFn[] = [];

    unlisteners.push(
      await events.onDownloadProgress((payload) => {
        status.value = `${payload.index}/${payload.total} · ${payload.name} · ${payload.message}`;
        if (payload.percent >= 0) percent.value = payload.percent;
        busy.value = true;
      }),
    );
    unlisteners.push(await events.onDownloadLog((payload) => pushLog(payload.level, payload.message)));
    unlisteners.push(
      await events.onDownloadDone((payload) => {
        busy.value = false;
        percent.value = payload.total > 0 ? 100 : 0;
        const summary = payload.cancelled
          ? `已取消（成功 ${payload.success} / 失败 ${payload.failed}）`
          : `完成：成功 ${payload.success} 个，失败 ${payload.failed} 个`;
        status.value = summary;
        pushLog(payload.failed > 0 ? 'error' : 'ok', summary);
      }),
    );
    unlisteners.push(
      await events.onColumnProgress((payload) => {
        source.setColumnHint(`${payload.text}（${payload.done}/${payload.total}）`);
        if (payload.total > 0) percent.value = (payload.done / payload.total) * 100;
      }),
    );

    return () => unlisteners.forEach((un) => un());
  }

  /** 初始化输出目录（后端默认值）。 */
  async function initDefaultOutput(): Promise<void> {
    try {
      const dir = await api.defaultOutputDir();
      if (dir) outputDir.value = dir;
    } catch {
      // 后端不可用时保持为空，用户可手动选择
    }
  }

  async function startDownload(
    targets: Episode[],
    options: { albumTitle?: string; pageUrls?: string[] } = {},
  ): Promise<void> {
    const source = useSourceStore();
    if (busy.value) {
      pushLog('error', '已有任务在执行');
      return;
    }
    if (targets.length === 0) {
      pushLog('error', '没有要下载的条目');
      return;
    }
    if (!outputDir.value.trim()) {
      pushLog('error', '请先选择输出目录');
      return;
    }
    const albumTitle = options.albumTitle ?? '';
    const items = targets.map((episode) => ({
      guid: episode.guid,
      title: episode.title,
      albumTitle: targets.length > 1 ? albumTitle : '',
      pageUrl: episode.url,
    }));
    const br = channel.value === 'hd' || source.qualityBr === 'auto' ? null : Number(source.qualityBr);

    busy.value = true;
    percent.value = 0;
    status.value = '正在启动…';
    clearLogs();
    try {
      await api.startDownload({
        items,
        outputDir: outputDir.value.trim(),
        br,
        channel: channel.value,
        workers: workers.value,
        makeMp4: true,
        keepTs: false,
        hdSeconds: hdSeconds.value,
      });
    } catch (exc) {
      busy.value = false;
      pushLog('error', toError(exc).message);
    }
  }

  async function cancel(): Promise<void> {
    await api.cancelTask().catch(() => undefined);
    pushLog('info', '已请求取消任务');
  }

  async function pickOutputDir(): Promise<void> {
    try {
      const picked = await openDialog({ directory: true, defaultPath: outputDir.value });
      if (typeof picked === 'string') outputDir.value = picked;
    } catch (exc) {
      pushLog('error', toError(exc).message);
    }
  }

  /** 启动时恢复自定义高清浏览器（须在 initEnv 之前调用，env 显示才会生效）。 */
  async function initHdBrowser(): Promise<void> {
    if (hdBrowser.value.trim()) {
      await api.setBrowser(hdBrowser.value.trim()).catch(() => undefined);
    }
  }

  /** 选择自定义高清浏览器（Chromium 内核），立即生效并持久化。 */
  async function pickHdBrowser(): Promise<void> {
    try {
      const picked = await openDialog({
        multiple: false,
        title: '选择高清解密用的浏览器（Chromium 内核）',
        filters: [{ name: '浏览器可执行文件', extensions: ['exe'] }],
      });
      if (typeof picked !== 'string' || !picked) return;
      await api.setBrowser(picked);
      hdBrowser.value = picked;
      pushLog('ok', `高清浏览器已设置为：${picked}`);
    } catch (exc) {
      pushLog('error', toError(exc).message);
    }
  }

  /** 还原为自动探测。 */
  async function resetHdBrowser(): Promise<void> {
    hdBrowser.value = '';
    await api.setBrowser('').catch(() => undefined);
    pushLog('info', '高清浏览器已还原为自动探测');
  }

  return {
    channel,
    outputDir,
    workers,
    hdSeconds,
    busy,
    status,
    percent,
    logs,
    pushLog,
    clearLogs,
    initEvents,
    initDefaultOutput,
    startDownload,
    cancel,
    pickOutputDir,
    hdBrowser,
    initHdBrowser,
    pickHdBrowser,
    resetHdBrowser,
  };
});
