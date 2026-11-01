<script setup lang="ts">
/** 根组件：Naive UI 主题provider（浅色 / 深色跟随 M3 令牌）。 */
import { computed } from 'vue';
import { NConfigProvider, NDialogProvider, NMessageProvider, darkTheme, zhCN, dateZhCN } from 'naive-ui';
import { useTheme } from '@/composables/useTheme';

const { isDark } = useTheme();
const theme = computed(() => (isDark.value ? darkTheme : null));
</script>

<template>
  <NConfigProvider :theme="theme" :locale="zhCN" :date-locale="dateZhCN" class="app-provider">
    <NMessageProvider placement="bottom-right">
      <NDialogProvider>
        <router-view />
      </NDialogProvider>
    </NMessageProvider>
  </NConfigProvider>
</template>

<style>
.app-provider {
  height: 100%;
}
.app-provider > .n-config-provider {
  height: 100%;
}
</style>
