<script setup lang="ts">
/** 关键词搜索模式。 */
import { NButton, NInput } from 'naive-ui';

import ResourceWorkspace from '@/components/workspace/ResourceWorkspace.vue';
import { useSourceStore } from '@/stores/source';
import { useDownloadStore } from '@/stores/download';

const source = useSourceStore();
const download = useDownloadStore();
</script>

<template>
  <div class="mode-view">
    <div class="param-card">
      <span class="field-label">关键词</span>
      <NInput
        v-model:value="source.keyword"
        size="small"
        class="grow"
        placeholder="剧名 / 节目名，例如：今日说法"
        @keydown.enter="source.loadResources()"
      />
      <NButton
        type="primary"
        size="small"
        :loading="source.resourceLoading"
        :disabled="download.busy"
        @click="source.loadResources()"
      >
        搜索
      </NButton>
    </div>
    <ResourceWorkspace />
  </div>
</template>
