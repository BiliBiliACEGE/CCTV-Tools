<script setup lang="ts">
/** 设置页：外观与下载偏好集中管理。 */
import { computed } from 'vue';
import { NButton, NInput, NInputNumber, NSelect, NTag } from 'naive-ui';

import { useAppStore } from '@/stores/app';
import { useDownloadStore } from '@/stores/download';
import { useTheme } from '@/composables/useTheme';

const download = useDownloadStore();
const app = useAppStore();
const { mode } = useTheme();

const themeOptions = [
  { label: '深色', value: 'dark' },
  { label: '浅色', value: 'light' },
  { label: '跟随系统', value: 'system' },
];

const browserLabel = computed(() => {
  const custom = download.hdBrowser.trim();
  if (custom) {
    const file = custom.replaceAll('\\', '/').split('/').pop();
    return `自定义 · ${file || custom}`;
  }
  return '自动探测';
});

function pickBrowser(): void {
  void download.pickHdBrowser().then(() => app.refreshBrowser());
}
function resetBrowser(): void {
  void download.resetHdBrowser().then(() => app.refreshBrowser());
}
</script>

<template>
  <div class="mode-view settings-view">
    <div class="param-card">
      <h3 class="settings-title">外观</h3>
      <div class="settings-row">
        <span class="field-label">主题</span>
        <NSelect v-model:value="mode" :options="themeOptions" size="small" class="w-select" />
      </div>
    </div>

    <div class="param-card">
      <h3 class="settings-title">下载</h3>
      <div class="settings-row">
        <span class="field-label">输出目录</span>
        <NInput
          v-model:value="download.outputDir"
          size="small"
          class="grow"
          placeholder="下载文件的保存位置"
          :disabled="download.busy"
        />
        <NButton size="small" :disabled="download.busy" @click="download.pickOutputDir()">选择</NButton>
      </div>
      <div class="settings-row">
        <span class="field-label">并发数</span>
        <NInputNumber
          :value="download.workers"
          size="small"
          class="w-number"
          :min="1"
          :disabled="download.busy"
          @update:value="(v: number | null) => (download.workers = Math.max(1, v ?? 8))"
        />
        <span class="param-hint">同时下载的分片数，过大可能被限流</span>
      </div>
      <div class="settings-row">
        <span class="field-label">高清浏览器</span>
        <NTag
          size="small"
          :bordered="false"
          class="browser-tag"
          :title="app.env?.browser || '未检测到 Chromium 内核浏览器'"
        >
          {{ browserLabel }}
        </NTag>
        <NButton size="small" :disabled="download.busy" @click="pickBrowser">自定义</NButton>
        <NButton
          v-if="download.hdBrowser"
          size="small"
          quaternary
          :disabled="download.busy"
          @click="resetBrowser"
        >
          还原
        </NButton>
      </div>
      <p class="param-hint">
        高清 720P 是央视私有加密流（CDRM），需 headless Chromium 解密下载；自动探测失败时可指定 Edge / Chrome 的
        exe 路径。
      </p>
    </div>
  </div>
</template>

<style scoped>
.settings-view {
  gap: 12px;
  overflow-y: auto;
}
.settings-title {
  margin: 0 0 12px;
  font-size: 13px;
  font-weight: 600;
  color: var(--m3-on-surface);
}
.settings-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-bottom: 10px;
  min-width: 0;
}
.settings-row:last-of-type {
  margin-bottom: 0;
}
.settings-row .field-label {
  width: 76px;
  flex-shrink: 0;
}
.w-select {
  width: 160px;
}
.w-number {
  width: 120px;
}
.settings-row .grow {
  flex: 1;
  min-width: 220px;
}
.browser-tag {
  max-width: 220px;
}
.browser-tag :deep(.n-tag__content) {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
</style>
