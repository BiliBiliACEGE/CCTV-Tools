/** 来源浏览状态：五种模式的参数、双列表、勾选、清晰度与预览。 */

import { defineStore } from 'pinia';
import { computed, ref } from 'vue';
import router from '@/router';

import { api, toError } from '@/lib/api';
import { albumRow, columnRow, searchRow, videoRow } from '@/lib/rows';
import type {
  Album,
  Column,
  Episode,
  Mode,
  PreviewTarget,
  Quality,
  ResourceRow,
} from '@/lib/types';
import { useDownloadStore } from './download';

/** 片库分类以后端下发为准，这份只是后端没起来时的兜底。 */
export const FALLBACK_LIBRARY_CATEGORIES = ['电视剧', '动画片', '纪录片', '特别节目'];
export const FALLBACK_TING_SECTIONS = ['首页', '热听榜', '历史', '电视剧', '全部', '文化', '健康课堂', '戏曲', '听书社区'];
/** 栏目往期的年份范围（`all` 表示从最早一期开始）。 */
export const COLUMN_RANGES = [
  { value: 'all', label: '全部往期' },
  { value: '10', label: '最近 10 年' },
  { value: '5', label: '最近 5 年' },
  { value: '3', label: '最近 3 年' },
  { value: '1', label: '最近 1 年' },
];

export const useSourceStore = defineStore('source', () => {
  const download = useDownloadStore();

  // ── 模式（与路由同步） ────────────────────────────────────────────
  const mode = ref<Mode>('search');

  // ── 参数 ─────────────────────────────────────────────────────────
  const keyword = ref('');
  const libCategory = ref(FALLBACK_LIBRARY_CATEGORIES[0]);
  const libCategoryOptions = ref<string[]>(FALLBACK_LIBRARY_CATEGORIES);
  const libYear = ref('');
  const libSc = ref('');
  const columnInput = ref('');
  const directLink = ref('');
  const colCategory = ref('全部');
  const colChannel = ref('全部');
  const colFilters = ref<{ categories: string[]; channels: string[] }>({ categories: [], channels: [] });
  const tingSections = ref<string[]>(FALLBACK_TING_SECTIONS);
  const tingSection = ref(FALLBACK_TING_SECTIONS[0]);
  /** 栏目往期年份范围：all / 10 / 5 / 3 / 1 */
  const columnRange = ref('all');
  /** 右列表筛选与排序（栏目往期用） */
  const episodeKeyword = ref('');
  const episodeYear = ref('all');
  const episodeOrder = ref<'desc' | 'asc'>('desc');

  // ── 左列表 ───────────────────────────────────────────────────────
  const resources = ref<ResourceRow[]>([]);
  const resourceHint = ref('');
  const resourceLoading = ref(false);
  const activeResourceKey = ref<string | null>(null);

  // ── 右列表 ───────────────────────────────────────────────────────
  const episodes = ref<Episode[]>([]);
  const episodeTitle = ref('');
  const episodeHint = ref('');
  const episodeLoading = ref(false);
  const selectedEpisodes = ref<Set<number>>(new Set());

  // ── 清晰度 ───────────────────────────────────────────────────────
  const qualities = ref<Quality[]>([]);
  const qualityBr = ref('auto');
  const probing = ref(false);
  let probeToken = 0;

  // ── 预览 ─────────────────────────────────────────────────────────
  const preview = ref<PreviewTarget | null>(null);
  const previewLoading = ref(false);
  const previewAudio = ref(false);

  // ── 悬浮卡片 ─────────────────────────────────────────────────────
  const hover = ref<{ info: import('@/lib/types').HoverInfo; x: number; y: number } | null>(null);
  function showHover(info: import('@/lib/types').HoverInfo, x: number, y: number) {
    hover.value = { info, x, y };
  }
  function hideHover() {
    hover.value = null;
  }

  // ── 派生 ─────────────────────────────────────────────────────────
  const plainQualities = computed(() => qualities.value.filter((q) => !q.encrypted));
  const encQualities = computed(() => qualities.value.filter((q) => q.encrypted));
  const currentChannelQualities = computed(() =>
    download.channel === 'hd' ? encQualities.value : plainQualities.value,
  );

  /** 右列表的可见条目：保留原始下标，筛选不会打乱勾选状态。 */
  const visibleEpisodes = computed(() => {
    const indexed = episodes.value.map((episode, index) => ({ episode, index }));
    if (mode.value !== 'column') return indexed;
    const kw = episodeKeyword.value.trim().toLowerCase();
    let list = indexed;
    if (kw) {
      list = list.filter(({ episode }) =>
        [episode.title, episode.date, episode.brief, episode.sc].join(' ').toLowerCase().includes(kw),
      );
    }
    if (episodeYear.value !== 'all') {
      list = list.filter(({ episode }) => (episode.date || '').startsWith(episodeYear.value));
    }
    return episodeOrder.value === 'asc' ? [...list].reverse() : list;
  });

  /** 可选的年份（由已有往期推出，倒序）。 */
  const episodeYears = computed(() => {
    const counts = new Map<string, number>();
    for (const episode of episodes.value) {
      const year = (episode.date || '').slice(0, 4);
      if (/^\d{4}$/.test(year)) counts.set(year, (counts.get(year) ?? 0) + 1);
    }
    return [...counts.entries()].sort((a, b) => b[0].localeCompare(a[0]));
  });

  const resourcePanelTitle = computed(() => {
    switch (mode.value) {
      case 'search':
        return '搜索结果';
      case 'library':
        return '片库专辑';
      case 'column':
        return '栏目 / 栏目大全';
      case 'ting':
        return '听音节目';
      default:
        return '4K 专辑';
    }
  });

  const episodePanelTitle = computed(() => {
    if (episodeTitle.value) return episodeTitle.value;
    switch (mode.value) {
      case 'search':
        return '视频';
      case 'ting':
        return '音频';
      case 'column':
        return '往期';
      default:
        return '剧集';
    }
  });

  // ── 动作 ─────────────────────────────────────────────────────────

  /** 初始化可选筛选项（分类 / 分区 / 栏目大全）。 */
  async function initFilters(): Promise<void> {
    api.tingSections().then((list) => (tingSections.value = list)).catch(() => undefined);
    api.columnFilters().then((list) => (colFilters.value = list)).catch(() => undefined);
    api
      .libraryCategories()
      .then((list) => {
        if (list.length > 0) libCategoryOptions.value = list;
      })
      .catch(() => undefined);
  }

  /** 切换模式：清空上一个模式已加载的列表与选择。 */
  function setMode(next: Mode): void {
    if (mode.value === next) return;
    mode.value = next;
    clearContent();
    hover.value = null;
    episodeKeyword.value = '';
    episodeYear.value = 'all';
    download.status = '';
  }

  /** 切换模式（带执行中守卫），由侧边栏调用。 */
  function switchMode(next: Mode): void {
    if (next === mode.value) return;
    if (download.busy) {
      download.pushLog('error', '有任务正在执行，暂不能切换模式');
      return;
    }
    void router.push({ name: next });
  }

  function clearContent(): void {
    resources.value = [];
    episodes.value = [];
    selectedEpisodes.value = new Set();
    qualities.value = [];
    qualityBr.value = 'auto';
    activeResourceKey.value = null;
    resourceHint.value = '';
    episodeTitle.value = '';
    episodeHint.value = '';
    episodeLoading.value = false;
    resourceLoading.value = false;
    probing.value = false;
    download.percent = 0;
  }

  function setColumnHint(text: string): void {
    resourceHint.value = text;
  }

  // ── 探测清晰度 ───────────────────────────────────────────────────
  async function probeQualities(guid: string): Promise<void> {
    if (!guid) {
      qualities.value = [];
      return;
    }
    const token = ++probeToken;
    probing.value = true;
    try {
      const list = await api.listQualities(guid);
      if (token !== probeToken) return;
      qualities.value = list;
      const plain = list.filter((quality) => !quality.encrypted);
      qualityBr.value =
        plain.length > 0 ? String(plain[0].br) : list.length > 0 ? String(list[0].br) : 'auto';
    } catch (exc) {
      if (token === probeToken) {
        qualities.value = [];
        episodeHint.value = `清晰度探测失败：${toError(exc).message}`;
      }
    } finally {
      if (token === probeToken) probing.value = false;
    }
  }

  // ── 加载左列表 ───────────────────────────────────────────────────
  async function loadResources(): Promise<void> {
    resourceLoading.value = true;
    resourceHint.value = '';
    episodes.value = [];
    selectedEpisodes.value = new Set();
    qualities.value = [];
    activeResourceKey.value = null;
    try {
      if (mode.value === 'search') {
        if (!keyword.value.trim()) throw new Error('请输入要搜索的关键词');
        const result = await api.searchVideos(keyword.value.trim());
        const rows = result.list.map(searchRow);
        resources.value = rows;
        resourceHint.value = `共 ${result.total} 条，显示 ${rows.length} 条`;
      } else if (mode.value === 'library') {
        const result = await api.listAlbums(libCategory.value, {
          year: libYear.value,
          sc: libSc.value,
          pageSize: 40,
        });
        resources.value = result.list.map(albumRow);
        resourceHint.value = `共 ${result.total} 部`;
      } else if (mode.value === 'fourk') {
        const result = await api.list4kAlbums();
        resources.value = result.list.map(albumRow);
        resourceHint.value = `共 ${result.total} 个 4K 专辑`;
      } else if (mode.value === 'ting') {
        const result = await api.listTingItems(tingSection.value);
        resources.value = result.list.map(videoRow);
        resourceHint.value = `${tingSection.value} · ${result.list.length} 条`;
      } else {
        // 栏目页
        const input = columnInput.value.trim();
        if (!input) {
          // 没填栏目名 → 按筛选条件浏览栏目大全
          const result = await api.browseColumns(colCategory.value, colChannel.value);
          resources.value = result.list.map(columnRow);
          resourceHint.value = `栏目大全 · 共 ${result.total} 个栏目（双击加载往期）`;
          return;
        }
        const resolved = await api.resolveColumn(input);
        if (resolved.candidates.length > 0) {
          resources.value = resolved.candidates.map(columnRow);
          resourceHint.value = `匹配到 ${resolved.candidates.length} 个栏目，请选择`;
          return;
        }
        resources.value = [
          {
            key: `column-${resolved.columnId}`,
            title: resolved.title || resolved.columnId,
            subtitle: resolved.site,
            payload: { topicId: resolved.columnId, name: resolved.title, site: resolved.site } as Column,
          },
        ];
        resourceHint.value = '已定位栏目，正在加载往期…';
        await loadColumnEpisodes(resolved.columnId, resolved.title);
      }
    } catch (exc) {
      resources.value = [];
      resourceHint.value = toError(exc).message;
      download.pushLog('error', toError(exc).message);
    } finally {
      resourceLoading.value = false;
    }
  }

  // ── 加载往期 ─────────────────────────────────────────────────────
  async function loadColumnEpisodes(topicId: string, title: string): Promise<void> {
    episodeLoading.value = true;
    episodeTitle.value = `${title || topicId} · 往期`;
    episodeHint.value = '正在划分时间块并逐年拉取…';
    selectedEpisodes.value = new Set();
    episodeKeyword.value = '';
    episodeYear.value = 'all';
    download.percent = 0;
    try {
      const since =
        columnRange.value === 'all' ? '' : String(new Date().getFullYear() - Number(columnRange.value) + 1);
      const result = await api.listColumnAll(topicId, since, '', 8);
      episodes.value = result.list;
      const [first, last] = result.years;
      episodeHint.value = [
        `共 ${result.total} 段 · ${first ?? '?'}-${last ?? '?'} · ${result.blocks} 个时间块`,
        result.truncated > 0 ? `⚠ ${result.truncated} 个时间块仍超上限` : '',
      ]
        .filter(Boolean)
        .join(' · ');
    } catch (exc) {
      episodes.value = [];
      episodeHint.value = toError(exc).message;
    } finally {
      episodeLoading.value = false;
      download.percent = 0;
    }
  }

  // ── 选中资源 ─────────────────────────────────────────────────────
  async function openResource(row: ResourceRow): Promise<void> {
    if (row.disabled) {
      download.pushLog('error', `「${row.title}」没有往期接口，无法加载`);
      return;
    }
    activeResourceKey.value = row.key;
    selectedEpisodes.value = new Set();
    qualities.value = [];

    if (mode.value === 'search') {
      const item = row.payload as { id: string; title: string; url: string; image: string; duration: string };
      const episode: Episode = {
        title: item.title,
        videoId: item.id,
        guid: '',
        url: item.url,
        image: item.image,
        length: item.duration,
        part: 1,
        sc: '',
        brief: '',
        partFabricated: false,
        date: '',
      };
      episodes.value = [episode];
      episodeTitle.value = item.title;
      episodeHint.value = '搜索结果 · 单集视频';
      return;
    }

    if (mode.value === 'ting') {
      const item = row.payload as Episode;
      episodeTitle.value = item.title;
      episodeHint.value = '听音节目 · 正在解析 guid…';
      try {
        const list = await api.resolveTingGuids([item]);
        episodes.value = list;
        episodeHint.value = '听音节目 · 单条音频';
      } catch (exc) {
        episodes.value = [item];
        episodeHint.value = `guid 解析失败：${toError(exc).message}`;
      }
      return;
    }

    if (mode.value === 'column') {
      const column = row.payload as Column;
      await loadColumnEpisodes(column.topicId, column.name);
      return;
    }

    // 片库 / 4K：列剧集
    const album = row.payload as Album;
    episodeLoading.value = true;
    episodeTitle.value = album.title;
    episodeHint.value = '正在加载剧集…';
    try {
      const list = await api.listAlbumEpisodes(album.albumId);
      episodes.value = list;
      episodeHint.value = `共 ${list.length} 集`;
      if (list.length > 0) void probeQualities(list[0].guid);
    } catch (exc) {
      episodes.value = [];
      episodeHint.value = toError(exc).message;
    } finally {
      episodeLoading.value = false;
    }
  }

  // ── 直接链接 ─────────────────────────────────────────────────────
  /** 把粘贴的视频页链接解析成一条可下载/可预览的条目，直接落到右列表。 */
  async function resolveDirectLink(): Promise<void> {
    const url = directLink.value.trim();
    if (!url) {
      download.pushLog('error', '请先粘贴视频页链接');
      return;
    }
    episodeLoading.value = true;
    episodeTitle.value = '直接链接';
    episodeHint.value = '正在解析链接…';
    try {
      const target = await api.previewResolve('', null, false, url);
      const item: Episode = {
        title: target.title || url,
        videoId: '',
        guid: target.guid,
        url,
        image: '',
        length: target.duration,
        part: 0,
        sc: target.channel,
        brief: '',
        partFabricated: false,
        date: '',
      };
      episodes.value = [item];
      selectedEpisodes.value = new Set([0]);
      episodeHint.value = target.summary || '已解析，勾选后可下载';
      download.pushLog('ok', `链接解析成功：${item.title}`);
      void probeQualities(target.guid);
    } catch (exc) {
      episodes.value = [];
      selectedEpisodes.value = new Set();
      episodeHint.value = toError(exc).message;
      download.pushLog('error', `链接解析失败：${toError(exc).message}`);
    } finally {
      episodeLoading.value = false;
    }
  }

  // ── 勾选 ─────────────────────────────────────────────────────────
  function toggleEpisode(index: number): void {
    const next = new Set(selectedEpisodes.value);
    if (next.has(index)) next.delete(index);
    else next.add(index);
    selectedEpisodes.value = next;
  }

  function toggleAll(): void {
    selectedEpisodes.value =
      selectedEpisodes.value.size === episodes.value.length
        ? new Set()
        : new Set(episodes.value.map((_, index) => index));
  }

  function invertSelection(): void {
    const next = new Set<number>();
    episodes.value.forEach((_, index) => {
      if (!selectedEpisodes.value.has(index)) next.add(index);
    });
    selectedEpisodes.value = next;
  }

  function selectFiltered(): void {
    selectedEpisodes.value = new Set(visibleEpisodes.value.map((item) => item.index));
  }

  function clearEpisodeFilter(): void {
    episodeKeyword.value = '';
    episodeYear.value = 'all';
  }

  // ── 预览 ─────────────────────────────────────────────────────────
  function previewItem(): { guid: string; pageUrl: string; audio: boolean } | null {
    const selectedIndex = [...selectedEpisodes.value][0];
    const episode =
      selectedIndex !== undefined
        ? episodes.value[selectedIndex]
        : episodes.value.length === 1
          ? episodes.value[0]
          : undefined;
    if (episode) {
      return { guid: episode.guid, pageUrl: episode.url, audio: mode.value === 'ting' };
    }
    const row = resources.value.find((item) => item.key === activeResourceKey.value);
    if (row) {
      const payload = row.payload as { guid?: string; url?: string; firstGuid?: string };
      return {
        guid: payload.guid || payload.firstGuid || '',
        pageUrl: payload.url || '',
        audio: mode.value === 'ting',
      };
    }
    return null;
  }

  async function openPreview(): Promise<void> {
    const item = previewItem();
    if (!item || (!item.guid && !item.pageUrl)) {
      download.pushLog('error', '请先选中一个资源或剧集');
      return;
    }
    previewLoading.value = true;
    previewAudio.value = item.audio;
    try {
      if (!item.guid) {
        // 搜索结果只有视频页地址，交给后端的预览解析处理
        download.pushLog('info', '正在解析视频 guid…');
      }
      const target = await api.previewResolve(item.guid, null, item.audio, item.pageUrl);
      preview.value = target;
    } catch (exc) {
      download.pushLog('error', `预览失败：${toError(exc).message}`);
    } finally {
      previewLoading.value = false;
    }
  }

  async function resolvePreviewQuality(br: number | null): Promise<void> {
    if (!preview.value) return;
    previewLoading.value = true;
    try {
      const target = await api.previewResolve(preview.value.guid, br, previewAudio.value, preview.value.pageUrl);
      preview.value = target;
    } catch (exc) {
      download.pushLog('error', `切换档位失败：${toError(exc).message}`);
    } finally {
      previewLoading.value = false;
    }
  }

  function closePreview(): void {
    void api.previewStop().catch(() => undefined);
    preview.value = null;
  }

  // ── 下载入口 ─────────────────────────────────────────────────────
  function downloadSelected(): void {
    const list = episodes.value.filter((_, index) => selectedEpisodes.value.has(index));
    const albumTitle = mode.value === 'library' || mode.value === 'fourk' ? episodeTitle.value : '';
    void download.startDownload(list, { albumTitle });
  }

  function downloadAll(): void {
    const albumTitle = mode.value === 'library' || mode.value === 'fourk' ? episodeTitle.value : '';
    void download.startDownload(episodes.value, { albumTitle });
  }

  return {
    mode,
    keyword,
    libCategory,
    libCategoryOptions,
    libYear,
    libSc,
    columnInput,
    directLink,
    colCategory,
    colChannel,
    colFilters,
    tingSections,
    tingSection,
    columnRange,
    episodeKeyword,
    episodeYear,
    episodeOrder,
    resources,
    resourceHint,
    resourceLoading,
    activeResourceKey,
    episodes,
    episodeTitle,
    episodeHint,
    episodeLoading,
    selectedEpisodes,
    qualities,
    qualityBr,
    probing,
    preview,
    previewLoading,
    previewAudio,
    hover,
    plainQualities,
    encQualities,
    currentChannelQualities,
    visibleEpisodes,
    episodeYears,
    resourcePanelTitle,
    episodePanelTitle,
    initFilters,
    setMode,
    switchMode,
    clearContent,
    setColumnHint,
    probeQualities,
    loadResources,
    loadColumnEpisodes,
    openResource,
    resolveDirectLink,
    toggleEpisode,
    toggleAll,
    invertSelection,
    selectFiltered,
    clearEpisodeFilter,
    showHover,
    hideHover,
    openPreview,
    resolvePreviewQuality,
    closePreview,
    downloadSelected,
    downloadAll,
  };
});
