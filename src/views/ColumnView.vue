<script setup lang="ts">
/** 栏目页模式：栏目名 / 栏目大全 / 往期筛选 + 直接链接。 */
import { computed } from 'vue';
import { NButton, NInput, NSelect } from 'naive-ui';

import ResourceWorkspace from '@/components/workspace/ResourceWorkspace.vue';
import DirectLinkBar from '@/components/workspace/DirectLinkBar.vue';
import { COLUMN_RANGES, useSourceStore } from '@/stores/source';
import { useDownloadStore } from '@/stores/download';

const source = useSourceStore();
const download = useDownloadStore();

const rangeOptions = COLUMN_RANGES.map((item) => ({ label: item.label, value: item.value }));
const categoryOptions = computed(() =>
  (source.colFilters.categories.length > 0 ? source.colFilters.categories : ['全部']).map((item) => ({
    label: item,
    value: item,
  })),
);
const channelOptions = computed(() =>
  (source.colFilters.channels.length > 0 ? source.colFilters.channels : ['全部']).map((item) => ({
    label: item,
    value: item,
  })),
);
const yearOptions = computed(() => [
  { label: '全部年份', value: 'all' },
  ...source.episodeYears.map(([year, count]) => ({ label: `${year}（${count}）`, value: year })),
]);
const orderOptions = [
  { label: '最新在上', value: 'desc' },
  { label: '最早在上', value: 'asc' },
];
</script>

<template>
  <div class="mode-view">
    <div class="param-card">
      <span class="field-label">栏目</span>
      <NInput
        v-model:value="source.columnInput"
        size="small"
        class="grow"
        placeholder="栏目名（如 今日说法）或栏目页地址，留空则浏览栏目大全"
        @keydown.enter="source.loadResources()"
      />
      <span class="field-label">时间范围</span>
      <NSelect v-model:value="source.columnRange" size="small" class="w-range" :options="rangeOptions" />
      <NButton
        type="primary"
        size="small"
        :loading="source.resourceLoading"
        :disabled="download.busy"
        @click="source.loadResources()"
      >
        加载
      </NButton>
    </div>

    <div class="param-card">
      <span class="field-label">栏目大全</span>
      <NSelect v-model:value="source.colCategory" size="small" class="w-filter" :options="categoryOptions" />
      <NSelect v-model:value="source.colChannel" size="small" class="w-filter" :options="channelOptions" />
      <NButton size="small" :disabled="source.resourceLoading || download.busy" @click="source.loadResources()">
        浏览栏目大全
      </NButton>
    </div>

    <DirectLinkBar />

    <div v-if="source.mode === 'column' && source.episodes.length > 0" class="param-card">
      <span class="field-label">筛选往期</span>
      <NInput
        v-model:value="source.episodeKeyword"
        size="small"
        class="grow"
        placeholder="按标题 / 日期 / 简介 过滤…"
      />
      <NSelect v-model:value="source.episodeYear" size="small" class="w-year" :options="yearOptions" />
      <span class="field-label">排序</span>
      <NSelect v-model:value="source.episodeOrder" size="small" class="w-order" :options="orderOptions" />
      <span class="param-hint">命中 {{ source.visibleEpisodes.length }} / {{ source.episodes.length }}</span>
      <NButton
        size="small"
        quaternary
        :disabled="source.visibleEpisodes.length === 0"
        @click="source.selectFiltered()"
      >
        选中筛选结果
      </NButton>
      <NButton
        v-if="source.episodeKeyword || source.episodeYear !== 'all'"
        size="small"
        quaternary
        @click="source.clearEpisodeFilter()"
      >
        清空筛选
      </NButton>
    </div>

    <ResourceWorkspace />
  </div>
</template>

<style scoped>
.w-range {
  width: 130px;
}
.w-filter {
  width: 130px;
}
.w-year {
  width: 140px;
}
.w-order {
  width: 110px;
}
</style>
