<script setup lang="ts">
/** 左侧导航：五种来源模式 + 底部主题 / 关于。 */
import { computed } from 'vue';
import { RouterLink, useRoute } from 'vue-router';
import { NIcon } from 'naive-ui';
import {
  SearchOutline,
  LibraryOutline,
  TvOutline,
  MusicalNotesOutline,
  SparklesOutline,
  MoonOutline,
  SunnyOutline,
  SettingsOutline,
  InformationCircleOutline,
} from '@vicons/ionicons5';

import MTooltip from '@/components/common/MTooltip.vue';
import { useAppStore } from '@/stores/app';
import { useTheme } from '@/composables/useTheme';

defineProps<{ compact?: boolean }>();

const route = useRoute();
const app = useAppStore();
const { isDark, toggleTheme } = useTheme();

const destinations = [
  { key: 'search', label: '关键词搜索', icon: SearchOutline },
  { key: 'library', label: '片库浏览', icon: LibraryOutline },
  { key: 'column', label: '栏目页', icon: TvOutline },
  { key: 'ting', label: '听音', icon: MusicalNotesOutline },
  { key: 'fourk', label: '4K专区', icon: SparklesOutline },
] as const;

const current = computed(() => String(route.name || 'search'));
</script>

<template>
  <nav class="sidebar" :class="{ compact }" aria-label="来源模式">
    <div class="sidebar-scopes">
      <MTooltip v-for="item in destinations" :key="item.key" placement="right" :disabled="!compact">
        <template #trigger>
          <RouterLink
            :to="{ name: item.key }"
            class="sidebar-item"
            :class="{ active: current === item.key }"
            :aria-current="current === item.key ? 'page' : undefined"
          >
            <NIcon :size="18" aria-hidden="true"><component :is="item.icon" /></NIcon>
            <span class="sidebar-label">{{ item.label }}</span>
          </RouterLink>
        </template>
        {{ item.label }}
      </MTooltip>
    </div>
    <div class="sidebar-bottom">
      <MTooltip placement="right" :disabled="!compact">
        <template #trigger>
          <RouterLink
            :to="{ name: 'settings' }"
            class="sidebar-item"
            :class="{ active: current === 'settings' }"
            :aria-current="current === 'settings' ? 'page' : undefined"
          >
            <NIcon :size="18" aria-hidden="true"><SettingsOutline /></NIcon>
            <span class="sidebar-label">设置</span>
          </RouterLink>
        </template>
        应用设置
      </MTooltip>
      <MTooltip placement="right" :disabled="!compact">
        <template #trigger>
          <button type="button" class="sidebar-item" aria-label="切换主题" @click="toggleTheme">
            <NIcon :size="18" aria-hidden="true">
              <MoonOutline v-if="isDark" />
              <SunnyOutline v-else />
            </NIcon>
            <span class="sidebar-label">{{ isDark ? '深色' : '浅色' }}</span>
          </button>
        </template>
        切换{{ isDark ? '浅色' : '深色' }}主题
      </MTooltip>
      <MTooltip placement="right" :disabled="!compact">
        <template #trigger>
          <button type="button" class="sidebar-item" aria-label="关于" @click="app.openAbout()">
            <NIcon :size="18" aria-hidden="true"><InformationCircleOutline /></NIcon>
            <span class="sidebar-label">关于</span>
          </button>
        </template>
        环境与版本信息
      </MTooltip>
    </div>
  </nav>
</template>

<style scoped>
.sidebar {
  height: 100%;
  min-height: 0;
  display: flex;
  flex-direction: column;
  padding: 8px;
  gap: 16px;
  background: var(--sidebar-bg);
}
.sidebar-scopes {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
}
.sidebar-bottom {
  flex-shrink: 0;
}
.sidebar-item {
  display: flex;
  align-items: center;
  gap: 10px;
  min-height: 38px;
  position: relative;
  overflow: hidden;
  width: 100%;
  padding: 8px 10px;
  margin-bottom: 4px;
  border-radius: 8px;
  color: var(--m3-on-surface-variant);
  text-align: left;
  transition:
    padding var(--navigation-duration) var(--navigation-easing),
    gap var(--navigation-duration) var(--navigation-easing),
    background-color 180ms ease,
    color 180ms ease;
}
.sidebar-item :deep(.n-icon) {
  flex-shrink: 0;
}
.sidebar-label {
  flex: 1;
  min-width: 0;
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
  transition: opacity var(--navigation-duration) var(--navigation-easing);
}
.sidebar-item:hover {
  background: var(--sidebar-hover-bg);
}
.sidebar-item.active {
  background: var(--sidebar-active-bg);
  color: var(--m3-on-surface);
}
.sidebar-item:focus-visible {
  outline: 2px solid var(--m3-primary);
  outline-offset: -2px;
}
.compact .sidebar-item {
  padding-inline: calc((var(--sidebar-width) - 34px) / 2);
  gap: 0;
}
.compact .sidebar-label {
  opacity: 0;
}
@media (prefers-reduced-motion: reduce) {
  .sidebar-item,
  .sidebar-label {
    transition-duration: 1ms;
  }
}
</style>
