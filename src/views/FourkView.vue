<script setup lang="ts">
/** 4K 专区模式：浏览全部 4K 专辑。 */
import { NButton } from 'naive-ui';

import ResourceWorkspace from '@/components/workspace/ResourceWorkspace.vue';
import DirectLinkBar from '@/components/workspace/DirectLinkBar.vue';
import { useSourceStore } from '@/stores/source';
import { useDownloadStore } from '@/stores/download';

const source = useSourceStore();
const download = useDownloadStore();
</script>

<template>
  <div class="mode-view">
    <div class="param-card">
      <NButton
        type="primary"
        size="small"
        :loading="source.resourceLoading"
        :disabled="download.busy"
        @click="source.loadResources()"
      >
        浏览 4K 专辑
      </NButton>
      <span class="param-hint">
        4K 专区最高 1080P：1080P（br=4000）有明文档位可直接下载/预览，720P 及以上另有加密档
      </span>
    </div>
    <DirectLinkBar />
    <ResourceWorkspace />
  </div>
</template>
