<script setup lang="ts">
/** 直接链接解析行：片库 / 栏目 / 4K 模式共用。 */
import { NButton, NInput } from 'naive-ui';
import { useSourceStore } from '@/stores/source';

const source = useSourceStore();
</script>

<template>
  <div class="param-card">
    <span class="field-label">直接链接</span>
    <NInput
      v-model:value="source.directLink"
      size="small"
      class="grow"
      placeholder="粘贴视频页地址（https://tv.cctv.com/…/VIDE….shtml），解析后落右侧列表"
      @keydown.enter="source.resolveDirectLink()"
    />
    <NButton size="small" :loading="source.episodeLoading" @click="source.resolveDirectLink()">解析链接</NButton>
  </div>
</template>
