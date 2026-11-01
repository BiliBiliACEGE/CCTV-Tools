<script setup lang="ts">
/** 悬浮详情卡片：鼠标停在列表行上时跟随光标显示完整信息（M3 浮层风格）。 */
import { computed } from 'vue';
import type { HoverInfo } from '@/lib/types';

const props = defineProps<{ info: HoverInfo; x: number; y: number }>();

const CARD_WIDTH = 340;
const CARD_MAX_HEIGHT = 360;
const GAP = 14;

const style = computed(() => {
  const viewportWidth = typeof window === 'undefined' ? 1280 : window.innerWidth;
  const viewportHeight = typeof window === 'undefined' ? 800 : window.innerHeight;
  // 贴近右边缘时翻到光标左侧；贴近下边缘时整体上移，避免被裁掉
  const flipX = props.x + GAP + CARD_WIDTH > viewportWidth;
  const flipY = props.y + GAP + CARD_MAX_HEIGHT > viewportHeight && props.y > CARD_MAX_HEIGHT;
  return {
    left: `${flipX ? Math.max(8, props.x - GAP - CARD_WIDTH) : props.x + GAP}px`,
    top: `${flipY ? props.y - GAP : props.y + GAP}px`,
    width: `${CARD_WIDTH}px`,
    maxHeight: `${CARD_MAX_HEIGHT}px`,
    transform: flipY ? 'translateY(-100%)' : undefined,
  };
});
</script>

<template>
  <div class="hover-card" :style="style">
    <div class="hover-card-title">{{ info.title || '（无标题）' }}</div>
    <img
      v-if="info.image"
      class="hover-card-image"
      :src="info.image"
      alt=""
      referrerpolicy="no-referrer"
      @error="($event.target as HTMLImageElement).style.display = 'none'"
    />
    <div class="hover-card-fields">
      <div v-for="(field, index) in info.fields.filter((f) => f.value !== '')" :key="`${field.label}-${index}`" class="hover-card-field">
        <span class="k">{{ field.label }}</span>
        <span class="v" :title="field.value">{{ field.value }}</span>
      </div>
    </div>
    <div v-if="info.note" class="hover-card-note">{{ info.note }}</div>
  </div>
</template>

<style scoped>
.hover-card {
  position: fixed;
  z-index: 2000;
  overflow-y: auto;
  padding: 14px 16px;
  border-radius: 12px;
  background: var(--m3-inverse-surface);
  color: var(--m3-on-inverse-surface);
  box-shadow: 0 8px 28px var(--m3-shadow);
  pointer-events: none;
  font-size: var(--font-size-sm);
}
.hover-card-title {
  font-weight: 600;
  font-size: var(--font-size-base);
  margin-bottom: 8px;
  overflow: hidden;
  text-overflow: ellipsis;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
}
.hover-card-image {
  width: 100%;
  border-radius: 8px;
  margin-bottom: 10px;
  display: block;
}
.hover-card-fields {
  display: flex;
  flex-direction: column;
  gap: 4px;
}
.hover-card-field {
  display: flex;
  gap: 10px;
  min-width: 0;
}
.hover-card-field .k {
  flex-shrink: 0;
  opacity: 0.64;
  min-width: 56px;
}
.hover-card-field .v {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.hover-card-note {
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid color-mix(in srgb, var(--m3-on-inverse-surface) 16%, transparent);
  opacity: 0.8;
  line-height: 1.5;
}
</style>
