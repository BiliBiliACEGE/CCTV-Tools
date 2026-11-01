<script lang="ts">
/** MTooltip — 统一延迟的 tooltip 包装，固定 500ms 出现。 */
export const TOOLTIP_DEFAULTS = {
  delay: 500,
} as const;
</script>

<script setup lang="ts">
import { NTooltip } from 'naive-ui';

const props = withDefaults(
  defineProps<{
    delay?: number;
    placement?:
      | 'top'
      | 'bottom'
      | 'left'
      | 'right'
      | 'top-start'
      | 'top-end'
      | 'bottom-start'
      | 'bottom-end'
      | 'left-start'
      | 'left-end'
      | 'right-start'
      | 'right-end';
    disabled?: boolean;
    duration?: number;
  }>(),
  {
    delay: TOOLTIP_DEFAULTS.delay,
    placement: undefined,
    disabled: undefined,
    duration: undefined,
  },
);
</script>

<template>
  <NTooltip :delay="props.delay" :placement="placement" :disabled="disabled" :duration="duration">
    <template #trigger>
      <slot name="trigger" />
    </template>
    <slot />
  </NTooltip>
</template>
