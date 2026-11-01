<script setup lang="ts">
/** 共享双列表工作区：左侧资源 / 右侧剧集，勾选与悬浮详情。 */
import { NSpin } from 'naive-ui';

import { useSourceStore } from '@/stores/source';
import { episodeHover, episodeNumber, resourceHover } from '@/lib/rows';

const source = useSourceStore();

function onResourceEnter(row: (typeof source.resources)[number], event: MouseEvent) {
  source.showHover(resourceHover(row, source.mode), event.clientX, event.clientY);
}

function onEpisodeEnter(episode: (typeof source.episodes)[number], index: number, event: MouseEvent) {
  source.showHover(episodeHover(episode, index), event.clientX, event.clientY);
}
</script>

<template>
  <div class="lists">
    <!-- ── 左列表：资源 ─────────────────────────────────────────── -->
    <section class="list-panel">
      <header class="list-head">
        <span class="title">{{ source.resourcePanelTitle }}</span>
        <NSpin v-if="source.resourceLoading" :size="14" />
        <span class="hint">{{ source.resourceHint }}</span>
      </header>
      <div class="list-body">
        <div v-if="source.resources.length === 0 && !source.resourceLoading" class="empty">
          暂无内容<br />先在上方输入条件并点击加载
        </div>
        <div
          v-for="(row, index) in source.resources"
          :key="row.key"
          class="row"
          :class="{ active: row.key === source.activeResourceKey, disabled: row.disabled }"
          @click="source.hideHover(); source.openResource(row)"
          @mouseenter="onResourceEnter(row, $event)"
          @mouseleave="source.hideHover()"
        >
          <span class="idx">{{ index + 1 }}</span>
          <span class="info">
            <span class="t1" :title="row.title">{{ row.title }}</span>
            <span v-if="row.subtitle" class="t2">{{ row.subtitle }}</span>
          </span>
          <span v-if="row.badge" class="badge">{{ row.badge }}</span>
        </div>
      </div>
    </section>

    <!-- ── 右列表：剧集 ─────────────────────────────────────────── -->
    <section class="list-panel">
      <header class="list-head">
        <span class="title">{{ source.episodePanelTitle }}</span>
        <NSpin v-if="source.episodeLoading" :size="14" />
        <template v-if="source.episodes.length > 0">
          <button class="link-btn" @click="source.toggleAll()">
            {{ source.selectedEpisodes.size === source.episodes.length ? '取消全选' : '全选' }}
          </button>
          <button class="link-btn" @click="source.invertSelection()">反选</button>
        </template>
        <span class="hint">{{ source.episodeHint }}</span>
      </header>
      <div class="list-body">
        <div v-if="source.episodes.length === 0 && !source.episodeLoading" class="empty">
          点击左侧条目加载内容<br />勾选后可下载或预览
        </div>
        <div v-else-if="source.visibleEpisodes.length === 0" class="empty">
          没有符合筛选条件的往期，试试放宽关键词或年份
        </div>
        <div
          v-for="{ episode, index } in source.visibleEpisodes"
          :key="`${episode.guid || episode.videoId || index}-${index}`"
          class="row"
          :class="{ active: source.selectedEpisodes.has(index) }"
          @click="source.hideHover(); source.toggleEpisode(index); if (episode.guid) source.probeQualities(episode.guid)"
          @mouseenter="onEpisodeEnter(episode, index, $event)"
          @mouseleave="source.hideHover()"
        >
          <span class="checkbox" :class="{ on: source.selectedEpisodes.has(index) }">✓</span>
          <span class="idx">{{ episodeNumber(episode, index) }}</span>
          <span class="info">
            <span class="t1" :title="episode.title">{{ episode.title }}</span>
            <span v-if="episode.date || episode.length || episode.brief" class="t2">
              {{ [episode.date, episode.length, episode.brief].filter(Boolean).join(' · ') }}
            </span>
          </span>
        </div>
      </div>
    </section>
  </div>
</template>

<style scoped>
.lists {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr);
  gap: 12px;
  height: 100%;
  min-height: 0;
}
.list-panel {
  display: flex;
  flex-direction: column;
  min-width: 0;
  min-height: 0;
  background: var(--panel-bg);
  border: 1px solid var(--panel-border);
  border-radius: 12px;
  overflow: hidden;
}
.list-head {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 14px;
  border-bottom: 1px solid var(--panel-border);
  min-height: 42px;
  flex-shrink: 0;
}
.list-head .title {
  font-weight: 600;
  font-size: var(--font-size-base);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.list-head .hint {
  margin-left: auto;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-xs);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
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
.list-body {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 6px;
}
.empty {
  height: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-sm);
  text-align: center;
  padding: 24px;
}
.row {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 8px 10px;
  border-radius: 8px;
  cursor: pointer;
  transition: background-color 150ms ease;
}
.row:hover {
  background: var(--row-hover-bg);
}
.row.active {
  background: var(--row-active-bg);
}
.row.disabled {
  opacity: 0.45;
  cursor: not-allowed;
}
.idx {
  flex-shrink: 0;
  min-width: 28px;
  text-align: right;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-xs);
  font-variant-numeric: tabular-nums;
}
.info {
  flex: 1;
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 2px;
}
.t1 {
  font-size: var(--font-size-sm);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.t2 {
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.badge {
  flex-shrink: 0;
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
  background: var(--m3-primary-container);
  color: var(--m3-on-primary-container);
}
.checkbox {
  flex-shrink: 0;
  width: 16px;
  height: 16px;
  border-radius: 4px;
  border: 1.5px solid var(--m3-outline);
  display: inline-flex;
  align-items: center;
  justify-content: center;
  font-size: 11px;
  line-height: 1;
  color: transparent;
  transition:
    background-color 150ms ease,
    border-color 150ms ease,
    color 150ms ease;
}
.checkbox.on {
  background: var(--m3-primary);
  border-color: var(--m3-primary);
  color: var(--m3-on-primary);
}
</style>
