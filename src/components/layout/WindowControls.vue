<script setup lang="ts">
/**
 * 窗口控制按钮 —— Windows 11 Fluent 风格的 46×32 无边框标题按钮。
 * 颜色取自 --m3-on-surface，自动适配浅色 / 深色主题。
 */
import { ref, onMounted, onUnmounted } from 'vue';
import { getCurrentWindow } from '@tauri-apps/api/window';
import MTooltip from '@/components/common/MTooltip.vue';

const emit = defineEmits<{ close: [] }>();

const appWindow = getCurrentWindow();
const isFocused = ref(true);
let unlistenFocus: (() => void) | null = null;

onMounted(async () => {
  unlistenFocus = await appWindow.onFocusChanged(({ payload }) => {
    isFocused.value = payload;
  });
});

onUnmounted(() => {
  unlistenFocus?.();
});

function minimize() {
  void appWindow.minimize();
}

function toggleMaximize() {
  void appWindow.toggleMaximize();
}

function close() {
  emit('close');
}
</script>

<template>
  <div class="caption-bar" :class="{ unfocused: !isFocused }">
    <MTooltip placement="bottom">
      <template #trigger>
        <button class="caption-btn" aria-label="最小化" @click="minimize">
          <svg width="10" height="1" viewBox="0 0 10 1" fill="none" aria-hidden="true">
            <path d="M0 .5h10" stroke="currentColor" stroke-width="1" />
          </svg>
        </button>
      </template>
      最小化
    </MTooltip>

    <MTooltip placement="bottom">
      <template #trigger>
        <button class="caption-btn" aria-label="最大化 / 还原" @click="toggleMaximize">
          <svg width="10" height="10" viewBox="0 0 10 10" fill="none" aria-hidden="true">
            <rect x="0.5" y="0.5" width="9" height="9" stroke="currentColor" stroke-width="1" />
          </svg>
        </button>
      </template>
      最大化 / 还原
    </MTooltip>

    <MTooltip placement="bottom-end">
      <template #trigger>
        <button class="caption-btn caption-close" aria-label="关闭" @click="close">
          <svg width="10" height="10" viewBox="0 0 10 10" fill="none" aria-hidden="true">
            <path d="M0 0l10 10M10 0L0 10" stroke="currentColor" stroke-width="1.2" />
          </svg>
        </button>
      </template>
      关闭
    </MTooltip>
  </div>
</template>

<style scoped>
.caption-bar {
  position: fixed;
  top: 0;
  right: 0;
  display: flex;
  height: 32px;
  z-index: 9999;
}

.caption-btn {
  width: 46px;
  height: 32px;
  border: none;
  border-radius: 0;
  background: transparent;
  color: var(--m3-on-surface);
  opacity: 0.7;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition:
    background-color 0.2s ease,
    opacity 0.2s ease;
  outline: none;
  padding: 0;
}

.caption-btn:hover {
  opacity: 1;
  background: color-mix(in srgb, var(--m3-on-surface) 8%, transparent);
}

.caption-btn:active {
  background: color-mix(in srgb, var(--m3-on-surface) 12%, transparent);
}

.caption-close:hover {
  background: #c42b1c;
  color: #fff;
  opacity: 1;
}

.caption-close:active {
  background: #b22a1b;
  color: #fff;
}

.unfocused .caption-btn {
  opacity: 0.4;
}

.unfocused .caption-btn:hover {
  opacity: 1;
}
</style>
