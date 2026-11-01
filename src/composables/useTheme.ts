/** 主题状态：深色 / 浅色 / 跟随系统，持久化到 localStorage。 */

import { ref, watch } from 'vue';
import { usePreferredDark, useStorage } from '@vueuse/core';

export type ThemeMode = 'dark' | 'light' | 'system';

const mode = useStorage<ThemeMode>('cctv-theme', 'dark');
const systemDark = usePreferredDark();
const isDark = ref(mode.value === 'system' ? systemDark.value : mode.value === 'dark');

watch(
  [mode, systemDark],
  ([value, sysDark]) => {
    isDark.value = value === 'system' ? sysDark : value === 'dark';
  },
  { immediate: true },
);

watch(
  isDark,
  (dark) => {
    document.documentElement.classList.toggle('dark', dark);
  },
  { immediate: true },
);

export function useTheme() {
  function setTheme(next: ThemeMode) {
    mode.value = next;
  }
  function toggleTheme() {
    mode.value = isDark.value ? 'light' : 'dark';
  }
  return { mode, isDark, setTheme, toggleTheme };
}
