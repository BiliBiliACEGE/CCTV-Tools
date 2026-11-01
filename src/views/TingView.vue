<script setup lang="ts">
/** 听音模式：分区加载音频节目。 */
import { computed } from 'vue';
import { NButton, NSelect } from 'naive-ui';

import ResourceWorkspace from '@/components/workspace/ResourceWorkspace.vue';
import { useSourceStore } from '@/stores/source';
import { useDownloadStore } from '@/stores/download';

const source = useSourceStore();
const download = useDownloadStore();

const sectionOptions = computed(() => source.tingSections.map((item) => ({ label: item, value: item })));
</script>

<template>
  <div class="mode-view">
    <div class="param-card">
      <span class="field-label">分区</span>
      <NSelect v-model:value="source.tingSection" size="small" class="w-section" :options="sectionOptions" />
      <NButton
        type="primary"
        size="small"
        :loading="source.resourceLoading"
        :disabled="download.busy"
        @click="source.loadResources()"
      >
        加载听音
      </NButton>
      <span class="param-hint">音频明文流，可直接下载为 m4a / mp3</span>
    </div>
    <ResourceWorkspace />
  </div>
</template>

<style scoped>
.w-section {
  width: 150px;
}
</style>
