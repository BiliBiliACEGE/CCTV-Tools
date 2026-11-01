<script setup lang="ts">
/** 片库浏览模式：分类 / 题材 / 年份 + 直接链接。 */
import { computed } from 'vue';
import { NButton, NInput, NSelect } from 'naive-ui';

import ResourceWorkspace from '@/components/workspace/ResourceWorkspace.vue';
import DirectLinkBar from '@/components/workspace/DirectLinkBar.vue';
import { useSourceStore } from '@/stores/source';
import { useDownloadStore } from '@/stores/download';

const source = useSourceStore();
const download = useDownloadStore();

const YEARS = ['', ...Array.from({ length: 12 }, (_, index) => String(new Date().getFullYear() - index))];
const yearOptions = computed(() => YEARS.map((item) => ({ label: item || '全部', value: item })));
const categoryOptions = computed(() => source.libCategoryOptions.map((item) => ({ label: item, value: item })));
</script>

<template>
  <div class="mode-view">
    <div class="param-card">
      <span class="field-label">分类</span>
      <NSelect v-model:value="source.libCategory" size="small" class="w-fixed" :options="categoryOptions" />
      <span class="field-label">题材</span>
      <NInput v-model:value="source.libSc" size="small" class="w-topic" placeholder="如 都市 / 谍战" />
      <span class="field-label">年份</span>
      <NSelect v-model:value="source.libYear" size="small" class="w-fixed" :options="yearOptions" />
      <NButton
        type="primary"
        size="small"
        :loading="source.resourceLoading"
        :disabled="download.busy"
        @click="source.loadResources()"
      >
        浏览片库
      </NButton>
    </div>
    <DirectLinkBar />
    <ResourceWorkspace />
  </div>
</template>

<style scoped>
.w-fixed {
  width: 130px;
}
.w-topic {
  width: 130px;
}
</style>
