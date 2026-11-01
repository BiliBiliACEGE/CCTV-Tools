<script setup lang="ts">
/** 预览弹窗：窗口内取帧 / 内嵌播放 + 外部播放器（NModal 版）。 */
import { computed, onMounted, onUnmounted, ref, watch } from 'vue';
import Hls from 'hls.js';
import { NButton, NModal, NSelect, NSpin } from 'naive-ui';
import { save } from '@tauri-apps/plugin-dialog';

import { api, toError } from '@/lib/api';
import { resolutionOf } from '@/lib/types';
import type { PlayerInfo } from '@/lib/types';
import { useSourceStore } from '@/stores/source';

/** 取帧时间点（秒）：1s 起跳过片头黑场，依次往后找有画面的位置。 */
const FRAME_POINTS = [1, 15, 45, 90, 180, 300];

const source = useSourceStore();

const target = computed(() => source.preview);
const loading = computed(() => source.previewLoading);

const frame = ref<string | null>(null);
const frameAt = ref(FRAME_POINTS[0]);
const grabbing = ref(false);
const note = ref('');
const error = ref('');
const players = ref<PlayerInfo[]>([]);
const player = ref('');
const playingInline = ref(false);
const inlineError = ref('');

const videoRef = ref<HTMLVideoElement | null>(null);
let hls: Hls | null = null;

const mediaUrl = computed(() => target.value?.mediaUrl ?? '');
const canPlay = computed(() => !!target.value && !target.value.encryptedOnly && mediaUrl.value !== '');
// 档位分两组：明文档位可直接预览；加密档（720P+）是央视私有 CDRM 流，
// hls.js / ffmpeg 都无法解码，只能走「高清通道」下载或官方页面观看
const plainQualities = computed(() => target.value?.qualities.filter((q) => !q.encrypted) ?? []);
const encryptedQualities = computed(() => target.value?.qualities.filter((q) => q.encrypted) ?? []);

const qualityOptions = computed(() => {
  const options: Array<Record<string, unknown>> = [];
  if (plainQualities.value.length === 0) {
    options.push({ label: '无明文档位', value: '' , disabled: true });
  } else {
    options.push({
      type: 'group',
      label: target.value?.audio ? '可预览' : '可预览（明文）',
      key: 'plain',
      children: plainQualities.value.map((quality) => ({
        label: `${quality.label}${resolutionOf(quality) ? ` · ${resolutionOf(quality)}` : ''}`,
        value: String(quality.br),
      })),
    });
  }
  if (encryptedQualities.value.length > 0) {
    options.push({
      type: 'group',
      label: '加密档（仅下载，无法预览）',
      key: 'enc',
      children: encryptedQualities.value.map((quality) => ({
        label: `${quality.label}${resolutionOf(quality) ? ` · ${resolutionOf(quality)}` : ''}`,
        value: String(quality.br),
        disabled: true,
      })),
    });
  }
  return options;
});

// 可用播放器
onMounted(() => {
  api
    .previewPlayers()
    .then((list) => {
      players.value = list;
      if (list.length > 0) player.value = list[0].path;
    })
    .catch(() => undefined);
});

// 取帧
async function grab(at: number): Promise<void> {
  if (!canPlay.value) return;
  grabbing.value = true;
  error.value = '';
  note.value = '';
  try {
    const dataUrl = await api.previewFrame(mediaUrl.value, target.value!.guid, at, 640);
    frame.value = dataUrl;
    frameAt.value = at;
  } catch (exc) {
    error.value = toError(exc).message;
  } finally {
    grabbing.value = false;
  }
}

// 取帧：明文可播时取第一帧；换档位（mediaUrl 变化）后自动重取
watch(
  [canPlay, mediaUrl],
  ([playable]) => {
    if (playable) void grab(FRAME_POINTS[0]);
  },
  { immediate: true },
);

// 内嵌播放
watch(
  [playingInline, canPlay, mediaUrl],
  ([active, playable]) => {
    if (!active || !playable) return;
    const video = videoRef.value;
    if (!video) return;
    inlineError.value = '';

    if (Hls.isSupported()) {
      const instance = new Hls({ enableWorker: true, lowLatencyMode: false });
      hls = instance;
      instance.loadSource(mediaUrl.value);
      instance.attachMedia(video);
      instance.on(Hls.Events.ERROR, (_event, data) => {
        if (data.fatal) {
          inlineError.value = `内嵌播放失败：${data.details}（可改用外部播放器）`;
        }
      });
      void video.play().catch(() => undefined);
    } else if (video.canPlayType('application/vnd.apple.mpegurl')) {
      video.src = mediaUrl.value;
      void video.play().catch(() => undefined);
    } else {
      inlineError.value = '当前环境不支持内嵌播放，请使用外部播放器';
    }
  },
  { flush: 'post' },
);

function stopInline(): void {
  hls?.destroy();
  hls = null;
  const video = videoRef.value;
  if (video) {
    video.pause();
    video.removeAttribute('src');
  }
  playingInline.value = false;
}

watch(target, () => {
  stopInline();
  error.value = '';
  note.value = '';
  inlineError.value = '';
  frame.value = null;
});

onUnmounted(() => {
  hls?.destroy();
  hls = null;
});

function cycleFrame(): void {
  const current = FRAME_POINTS.indexOf(frameAt.value);
  const next = FRAME_POINTS[(current + 1) % FRAME_POINTS.length];
  void grab(next);
}

async function playExternal(): Promise<void> {
  try {
    await api.previewPlay(mediaUrl.value, target.value?.title ?? '', player.value);
    note.value = '已交给外部播放器打开';
  } catch (exc) {
    error.value = toError(exc).message;
  }
}

async function copyUrl(): Promise<void> {
  try {
    await navigator.clipboard.writeText(mediaUrl.value);
    note.value = '流地址已复制到剪贴板';
  } catch {
    note.value = mediaUrl.value;
  }
}

async function saveFrame(): Promise<void> {
  try {
    const path = await save({
      defaultPath: `${target.value?.title || target.value?.guid || 'frame'}.jpg`,
      filters: [{ name: 'JPEG 图片', extensions: ['jpg'] }],
    });
    if (!path) return;
    await api.previewSaveFrame(mediaUrl.value, frameAt.value, 1280, path);
    note.value = `已保存 1280 宽截图：${path}`;
  } catch (exc) {
    error.value = toError(exc).message;
  }
}

function onQualityChange(value: string | number | null): void {
  stopInline();
  void source.resolvePreviewQuality(value === null || value === '' ? null : Number(value));
}
</script>

<template>
  <NModal
    :show="!!target"
    preset="card"
    style="width: min(880px, 92vw)"
    transform-origin="center"
    :title="target?.title || target?.guid || '预览'"
    :bordered="false"
    @update:show="(value: boolean) => { if (!value) source.closePreview(); }"
  >
    <template #header-extra>
      <span class="head-extra">
        <span v-if="target?.duration" class="badge">{{ target.duration }}</span>
        <NSpin v-if="loading" :size="14" />
      </span>
    </template>

    <div class="modal-body">
      <div class="stage-col">
        <div class="stage">
          <video v-if="playingInline && canPlay" ref="videoRef" controls playsinline class="stage-video" />
          <img v-else-if="frame" :src="frame" alt="预览帧" class="stage-img" />
          <div v-else-if="target?.encryptedOnly" class="placeholder">
            该视频只有加密档（720P 及以上）<br />软件内无法解码预览<br />
            <span class="placeholder-sub">请用浏览器打开视频页，或走「高清通道」下载</span>
          </div>
          <div v-else-if="grabbing" class="placeholder"><NSpin :size="18" /> 正在取帧…</div>
          <div v-else class="placeholder">暂无预览图</div>
        </div>

        <div v-if="error || inlineError" class="hint-box warn">{{ error || inlineError }}</div>
        <div v-if="note" class="hint-box">{{ note }}</div>
      </div>

      <div class="side">
        <div class="block">
          <span class="label">档位</span>
          <NSelect
            size="small"
            :value="target?.quality?.br != null ? String(target.quality.br) : ''"
            :options="qualityOptions"
            :disabled="loading"
            @update:value="onQualityChange"
          />
          <div v-if="encryptedQualities.length > 0" class="hint-box compact-hint">
            720P 及以上是央视私有加密流（CDRM），软件内无法解码播放。需要高清请走主界面「高清通道」下载解密，或打开官方视频页在线观看。
          </div>
        </div>

        <div class="block">
          <span class="label">当前流</span>
          <div class="summary">{{ target?.summary || '—' }}</div>
        </div>

        <template v-if="canPlay">
          <div class="block">
            <span class="label">画面</span>
            <div class="btn-row">
              <NButton v-if="playingInline" size="small" @click="stopInline">⏹ 停止</NButton>
              <NButton v-else size="small" type="primary" @click="playingInline = true">▶ 窗口内播放</NButton>
              <NButton size="small" :disabled="grabbing || playingInline" @click="cycleFrame">
                {{ grabbing ? '取帧中…' : '换一帧' }}
              </NButton>
            </div>
          </div>

          <div class="block">
            <span class="label">外部播放器</span>
            <NSelect
              v-model:value="player"
              size="small"
              :options="
                players.length === 0
                  ? [{ label: '未检测到播放器', value: '', disabled: true }]
                  : players.map((item) => ({ label: item.name, value: item.path }))
              "
            />
            <div class="btn-row">
              <NButton size="small" :disabled="players.length === 0" @click="playExternal">▶ 用它播放</NButton>
              <NButton size="small" @click="api.previewStop().catch(() => undefined)">⏹ 结束</NButton>
            </div>
          </div>

          <div class="block">
            <span class="label">保存 / 复制</span>
            <div class="btn-row">
              <NButton size="small" :disabled="!frame" @click="saveFrame">另存图片</NButton>
              <NButton size="small" @click="copyUrl">复制流地址</NButton>
            </div>
          </div>
        </template>
        <div v-else class="hint-box warn">
          预览只覆盖明文档位。720P 及以上是央视私有加密流（CDRM），需要走「高清通道」用浏览器解密下载。
        </div>

        <div class="block">
          <NButton size="small" :disabled="!target?.pageUrl" @click="target?.pageUrl && api.openUrl(target.pageUrl)">
            打开官方视频页
          </NButton>
        </div>
      </div>
    </div>

    <template #footer>
      <span class="foot-note">截图时间点：{{ frameAt }}s · 明文档位由 CDN 直连，窗口内播放无需解密</span>
    </template>
  </NModal>
</template>

<style scoped>
.head-extra {
  display: inline-flex;
  align-items: center;
  gap: 8px;
  max-width: 300px;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.badge {
  padding: 1px 8px;
  border-radius: 999px;
  font-size: 11px;
  background: var(--m3-primary-container);
  color: var(--m3-on-primary-container);
}
.modal-body {
  display: grid;
  grid-template-columns: minmax(0, 1.4fr) minmax(240px, 1fr);
  gap: 14px;
}
.stage-col {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 8px;
}
.stage {
  aspect-ratio: 16 / 9;
  border-radius: 10px;
  background: color-mix(in srgb, var(--m3-on-surface) 6%, transparent);
  display: flex;
  align-items: center;
  justify-content: center;
  overflow: hidden;
}
.stage-video,
.stage-img {
  width: 100%;
  height: 100%;
  object-fit: contain;
}
.placeholder {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 6px;
  color: var(--m3-on-surface-variant);
  font-size: var(--font-size-sm);
  text-align: center;
  padding: 16px;
}
.placeholder-sub {
  font-size: var(--font-size-xs);
  opacity: 0.8;
}
.side {
  min-width: 0;
  display: flex;
  flex-direction: column;
  gap: 12px;
}
.block {
  display: flex;
  flex-direction: column;
  gap: 6px;
}
.block .label {
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}
.btn-row {
  display: flex;
  gap: 6px;
  flex-wrap: wrap;
}
.summary {
  font-size: var(--font-size-xs);
  line-height: 1.6;
  color: var(--m3-on-surface-variant);
  word-break: break-all;
  user-select: text;
}
.hint-box {
  padding: 8px 10px;
  border-radius: 8px;
  font-size: var(--font-size-xs);
  line-height: 1.6;
  background: var(--m3-info-container);
  color: var(--m3-on-info-container);
  word-break: break-all;
}
.hint-box.warn {
  background: var(--m3-warning-container);
  color: var(--m3-on-warning-container);
}
.compact-hint {
  font-size: 11px;
}
.foot-note {
  font-size: var(--font-size-xs);
  color: var(--m3-on-surface-variant);
}

@media (max-width: 720px) {
  .modal-body {
    grid-template-columns: 1fr;
  }
}
</style>
