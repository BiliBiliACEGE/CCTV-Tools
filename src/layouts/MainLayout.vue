<script setup lang="ts">
/** 主布局：无边框窗口外壳 + 侧边栏 + 页头 + 内容 + 下载坞 / 日志台。 */
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import { useRoute } from 'vue-router';
import { getCurrentWindow } from '@tauri-apps/api/window';
import {
  NButton,
  NInputNumber,
  NModal,
  NProgress,
  NSelect,
  NTag,
} from 'naive-ui';

import AppSidebar from '@/components/layout/AppSidebar.vue';
import WindowControls from '@/components/layout/WindowControls.vue';
import HoverCard from '@/components/workspace/HoverCard.vue';
import PreviewDialog from '@/components/preview/PreviewDialog.vue';
import { useAppStore } from '@/stores/app';
import { useSourceStore } from '@/stores/source';
import { useDownloadStore } from '@/stores/download';
import { useTheme } from '@/composables/useTheme';
import { resolutionOf } from '@/lib/types';
import type { Mode } from '@/lib/types';

const route = useRoute();
const app = useAppStore();
const source = useSourceStore();
const download = useDownloadStore();
const { isDark } = useTheme();

const pageTitle = computed(() => (route.meta.title as string) || '央视工具箱');
const versionTag = computed(() => {
  const info = app.env;
  return info ? `v${info.version}` : '';
});

// 路由 → 模式同步（切换模式会清空上一个模式的内容；设置页等非模式路由不参与）
const MODE_NAMES = new Set<string>(['search', 'library', 'column', 'ting', 'fourk']);
watch(
  () => route.name,
  (name) => {
    if (typeof name === 'string' && MODE_NAMES.has(name)) source.setMode(name as Mode);
  },
  { immediate: true },
);

onMounted(() => {
  // 先恢复自定义浏览器，env 自检的浏览器显示才会反映自定义值
  void download.initHdBrowser().then(() => app.initEnv());
  void source.initFilters();
  void download.initDefaultOutput();
  void download.initEvents().then((unlisten) => {
    unlistenEvents = unlisten;
  });
});

let unlistenEvents: (() => void) | null = null;
onUnmounted(() => {
  unlistenEvents?.();
  unlistenEvents = null;
});

// ── 下载坞 ──────────────────────────────────────────────────────────
const channelOptions = computed(() => {
  const options = [
    { label: '明文档位（快）', value: 'standard' },
    { label: '高清 720P（浏览器解密）', value: 'hd' },
  ];
  if (source.mode === 'ting') options.push({ label: '音频（听音）', value: 'audio' });
  return options;
});

const qualityOptions = computed(() => [
  { label: '自动（最高）', value: 'auto' },
  ...source.currentChannelQualities.map((quality) => ({
    label: `${quality.label}${resolutionOf(quality) ? ` · ${resolutionOf(quality)}` : ''}`,
    value: String(quality.br),
  })),
]);

const showCancel = computed(
  () => download.busy || (source.episodeLoading && source.mode === 'column'),
);

// ── 日志台 ──────────────────────────────────────────────────────────
const logsOpen = ref(true);
const logRef = ref<HTMLDivElement | null>(null);
watch(
  () => download.logs.length,
  () => {
    if (logRef.value) logRef.value.scrollTop = logRef.value.scrollHeight;
  },
);

function closeWindow() {
  void getCurrentWindow().close();
}
</script>

<template>
  <div id="container">
    <div class="window-chrome" data-tauri-drag-region />
    <div class="sidebar-heading" data-tauri-drag-region>
      <h2 data-tauri-drag-region>央视工具箱</h2>
      <span v-if="versionTag" class="version">{{ versionTag }}</span>
    </div>
    <AppSidebar class="sidebar-slot" :compact="false" />
    <header class="page-header" data-tauri-drag-region>
      <div class="page-title-slot" data-tauri-drag-region>
        <Transition name="page-title" mode="out-in">
          <h1 :key="pageTitle" data-tauri-drag-region>{{ pageTitle }}</h1>
        </Transition>
      </div>
      <NTag v-if="isDark" round size="small" :bordered="false" class="theme-tag">深色</NTag>
      <NTag v-else round size="small" :bordered="false" class="theme-tag">浅色</NTag>
    </header>

    <main class="content">
      <router-view v-slot="{ Component }">
        <Transition name="fade" mode="out-in" appear>
          <component :is="Component" />
        </Transition>
      </router-view>
    </main>

    <footer class="content-footer">
      <div class="dock">
        <div class="dock-actions">
          <span class="field-label">通道</span>
          <NSelect
            v-model:value="download.channel"
            :options="channelOptions"
            size="small"
            class="w-channel"
            :disabled="download.busy"
          />

          <span class="field-label">清晰度</span>
          <NSelect
            v-model:value="source.qualityBr"
            :options="qualityOptions"
            size="small"
            class="w-quality"
            :disabled="download.busy"
          />

          <template v-if="download.channel === 'hd'">
            <span class="field-label">只取前</span>
            <NInputNumber
              :value="download.hdSeconds"
              size="small"
              class="w-seconds"
              :min="0"
              :disabled="download.busy"
              @update:value="(v: number | null) => (download.hdSeconds = v ?? 0)"
            >
              <template #suffix>秒</template>
            </NInputNumber>
          </template>

          <NButton
            type="primary"
            size="small"
            :disabled="download.busy || source.selectedEpisodes.size === 0"
            @click="source.downloadSelected()"
          >
            下载选中（{{ source.selectedEpisodes.size }}）
          </NButton>
          <NButton size="small" :disabled="download.busy || source.episodes.length === 0" @click="source.downloadAll()">
            下载全部（{{ source.episodes.length }}）
          </NButton>
          <NButton size="small" :loading="source.previewLoading" @click="source.openPreview()">
            {{ source.mode === 'ting' ? '试听选中' : '预览选中' }}
          </NButton>
          <NButton v-if="showCancel" size="small" type="error" secondary @click="download.cancel()">
            取消任务
          </NButton>

          <span class="spacer" />
          <button class="link-btn" @click="logsOpen = !logsOpen">{{ logsOpen ? '收起日志' : '展开日志' }}</button>
        </div>

        <div class="progress-row">
          <NProgress
            type="line"
            :percentage="Math.min(100, Math.max(0, download.percent))"
            :show-indicator="false"
            class="progress-track"
          />
          <span class="status-line">
            <span class="status-text">{{ download.status || '就绪' }}</span>
          </span>
        </div>

        <div v-show="logsOpen" ref="logRef" class="dock-logs">
          <div v-if="download.logs.length === 0" class="log-line info">日志会显示在这里</div>
          <div v-for="(log, index) in download.logs" :key="index" class="log-line" :class="log.level">
            {{ log.message }}
          </div>
        </div>
      </div>
    </footer>

    <WindowControls @close="closeWindow" />

    <HoverCard v-if="source.hover" :info="source.hover.info" :x="source.hover.x" :y="source.hover.y" />
    <PreviewDialog />
    <NModal
      :show="app.aboutVisible"
      preset="card"
      title="关于 央视工具箱"
      style="width: 460px"
      transform-origin="center"
      @update:show="(value: boolean) => (value ? undefined : app.closeAbout())"
    >
      <div class="about-body">
        <div class="about-row"><span class="k">版本</span><span class="v">v{{ app.env?.version ?? '-' }}</span></div>
        <div class="about-row"><span class="k">运行环境</span><span class="v">{{ app.env?.runtime || 'Tauri + Vue + Rust' }}</span></div>
        <div class="about-row"><span class="k">ffmpeg</span><span class="v">{{ app.env?.ffmpeg || '未检测到（将保存为 .ts）' }}</span></div>
        <div class="about-row"><span class="k">ffplay</span><span class="v">{{ app.env?.ffplay || '未检测到' }}</span></div>
        <div class="about-row"><span class="k">高清浏览器</span><span class="v">{{ app.env?.browser || '未检测到（Edge / Chrome 都没有）' }}</span></div>
        <div class="about-row"><span class="k">默认输出</span><span class="v">{{ app.env?.defaultOutput || '-' }}</span></div>
        <p class="about-note">片库视频下载 / 栏目往期 / 听音音频 / 视频预览 —— 通过分析央视网接口实现，仅供学习研究。</p>
      </div>
    </NModal>
  </div>
</template>

<style scoped>
#container {
  display: grid;
  grid-template-columns: var(--sidebar-width) minmax(0, 1fr);
  grid-template-rows: 32px 56px minmax(0, 1fr) auto;
  transition: grid-template-columns var(--navigation-duration) var(--navigation-easing);
  height: 100vh;
  position: relative;
  overflow: hidden;
  background: var(--main-bg);
}
.window-chrome {
  grid-column: 1 / -1;
  grid-row: 1;
  background: linear-gradient(
    to right,
    var(--sidebar-bg) 0 var(--sidebar-width),
    var(--main-bg) var(--sidebar-width) 100%
  );
}
.sidebar-heading {
  grid-column: 1;
  grid-row: 2;
  display: flex;
  align-items: center;
  gap: 8px;
  padding-inline: 20px;
  overflow: hidden;
  background: var(--sidebar-bg);
}
.sidebar-heading h2 {
  margin: 0;
  font-size: 16px;
  line-height: 24px;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.sidebar-heading .version {
  flex-shrink: 0;
  font-size: 11px;
  color: var(--m3-on-surface-variant);
}
.sidebar-slot {
  grid-column: 1;
  grid-row: 3 / 5;
  min-height: 0;
}
.page-header {
  grid-column: 2;
  grid-row: 2;
  display: flex;
  align-items: flex-end;
  gap: 12px;
  margin-inline: var(--content-gutter);
  padding-bottom: 12px;
  border-bottom: 2px solid var(--panel-border);
  min-width: 0;
}
.page-title-slot {
  flex: 1;
  min-width: 0;
}
.page-header h1 {
  margin: 0;
  font-size: 16px;
  line-height: 24px;
  font-weight: 500;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.theme-tag {
  flex-shrink: 0;
  margin-bottom: 4px;
  background: var(--sidebar-active-bg);
  color: var(--m3-on-surface);
}
.content {
  grid-column: 2;
  grid-row: 3;
  min-width: 0;
  min-height: 0;
  overflow: hidden;
  padding: 12px var(--content-gutter) 0;
  display: flex;
  flex-direction: column;
}
.content > * {
  flex: 1;
  min-height: 0;
}
.content-footer {
  grid-column: 2;
  grid-row: 4;
  min-width: 0;
  padding: 10px var(--content-gutter) 12px;
}
.dock {
  display: flex;
  flex-direction: column;
  gap: 8px;
  padding: 12px 14px;
  background: var(--panel-bg);
  border: 1px solid var(--panel-border);
  border-radius: 12px;
}
.dock-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  min-width: 0;
}
.field-label {
  flex-shrink: 0;
  font-size: var(--font-size-sm);
  color: var(--m3-on-surface-variant);
}
.spacer {
  flex: 1;
}
.w-channel {
  width: 200px;
}
.w-quality {
  width: 190px;
}
.w-seconds {
  width: 110px;
}
.link-btn {
  color: var(--m3-primary);
  font-size: var(--font-size-xs);
  padding: 2px 6px;
  border-radius: 6px;
  transition: background-color 150ms ease;
}
.link-btn:hover {
  background: var(--row-hover-bg);
}
.progress-row {
  display: flex;
  align-items: center;
  gap: 12px;
  min-width: 0;
}
.progress-track {
  flex: 1;
  min-width: 0;
}
.status-line {
  flex-shrink: 0;
  max-width: 46%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}
.dock-logs {
  height: 116px;
  overflow-y: auto;
  padding: 8px 10px;
  border-radius: 8px;
  background: color-mix(in srgb, var(--m3-on-surface) 4%, transparent);
  font-size: var(--font-size-xs);
  line-height: 1.7;
  font-variant-numeric: tabular-nums;
}
.log-line {
  word-break: break-all;
}
.log-line.ok {
  color: var(--m3-success);
}
.log-line.error {
  color: var(--m3-error);
}
.log-line.info {
  color: var(--m3-on-surface-variant);
}
.about-body {
  display: flex;
  flex-direction: column;
  gap: 6px;
  font-size: var(--font-size-sm);
}
.about-row {
  display: flex;
  gap: 12px;
  min-width: 0;
}
.about-row .k {
  flex-shrink: 0;
  width: 72px;
  color: var(--m3-on-surface-variant);
}
.about-row .v {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  user-select: text;
}
.about-note {
  margin-top: 8px;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-xs);
  line-height: 1.6;
}

@media (max-width: 699px) {
  .sidebar-heading h2 {
    opacity: 0;
    pointer-events: none;
  }
}
</style>
