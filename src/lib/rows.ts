/** 列表行的构造与悬浮详情（纯函数，与 store 解耦）。 */

import type { Album, Column, Episode, HoverInfo, Mode, ResourceRow, SearchItem } from './types';

/** 期数展示：有真实期号就用期号，否则用列表序号。 */
export function episodeNumber(episode: Episode, index: number): string {
  return episode.part > 0 ? String(episode.part) : String(index + 1);
}

/** 剧集（右列表）的悬浮详情。 */
export function episodeHover(episode: Episode, index: number): HoverInfo {
  const brief = (episode.brief || '').replace(/\s+/g, ' ').trim();
  return {
    title: episode.title || '（无标题）',
    image: episode.image || undefined,
    fields: [
      { label: '期数', value: `第 ${episodeNumber(episode, index)} 期${episode.partFabricated ? '（推算）' : ''}` },
      { label: '播出', value: episode.date || '' },
      { label: '时长', value: episode.length || '' },
      { label: '频道', value: episode.sc || '' },
      { label: 'guid', value: episode.guid || '（待解析）' },
      { label: '视频页', value: episode.url || '' },
    ],
    note: brief ? (brief.length > 160 ? `${brief.slice(0, 160)}…` : brief) : undefined,
  };
}

/** 左列表条目的悬浮详情。 */
export function resourceHover(row: ResourceRow, mode: Mode): HoverInfo {
  const payload = row.payload as Record<string, unknown>;
  const text = (key: string) => {
    const value = payload?.[key];
    return value === undefined || value === null ? '' : String(value);
  };
  if (mode === 'library' || mode === 'fourk') {
    const count = text('count');
    return {
      title: row.title,
      image: text('image') || undefined,
      fields: [
        { label: '分类', value: text('fc') },
        { label: '年份 / 地区', value: [text('year'), text('area')].filter(Boolean).join(' · ') },
        { label: '主题', value: text('sc') },
        { label: '集数', value: count ? `${count} 集` : '' },
        { label: '主演', value: text('actors') },
        { label: '首集 guid', value: text('firstGuid') },
      ],
      note: text('brief') || undefined,
    };
  }
  if (mode === 'column') {
    return {
      title: row.title,
      fields: [
        { label: '往期 ID', value: text('topicId') || '（该栏目没有往期接口）' },
        { label: '频道', value: text('channel') },
        { label: '分类', value: [text('fc'), text('sc')].filter(Boolean).join(' · ') },
        { label: '栏目页', value: text('site') },
      ],
      note: text('topicId') ? '双击加载全部往期' : '没有 TOPC 往期 ID，无法按栏目拉取',
    };
  }
  // 搜索 / 听音条目本身就是视频
  return {
    title: row.title,
    image: text('image') || undefined,
    fields: [
      { label: '频道', value: text('channel') || text('sc') },
      { label: '时长', value: text('duration') || text('length') },
      { label: '发布时间', value: text('uploadTime') || text('date') },
      { label: 'videoId', value: text('id') || text('videoId') },
      { label: 'guid', value: text('guid') || '（待解析）' },
      { label: '视频页', value: text('url') },
    ],
  };
}

/** 把搜索结果转成左列表行。 */
export function searchRow(item: SearchItem, index: number): ResourceRow {
  return {
    key: `search-${item.id || index}`,
    title: item.title,
    subtitle: [item.channel, item.uploadTime, item.duration].filter(Boolean).join(' · '),
    payload: item,
  };
}

/** 把专辑转成左列表行。 */
export function albumRow(album: Album, index: number): ResourceRow {
  const parts = [album.year, album.area, album.sc].filter(Boolean);
  if (album.count) parts.push(`${album.count} 集`);
  return {
    key: `album-${album.albumId || index}`,
    title: album.title,
    subtitle: parts.join(' · '),
    payload: album,
    badge: album.fc === '4K专区' ? '4K' : undefined,
  };
}

export function columnRow(column: Column, index: number): ResourceRow {
  return {
    key: `column-${column.topicId || column.site || index}`,
    title: column.name,
    subtitle: [column.channel, column.fc, column.sc].filter(Boolean).join(' · '),
    payload: column,
    disabled: !column.topicId,
    badge: column.topicId ? undefined : '无往期接口',
  };
}

export function videoRow(episode: Episode, index: number): ResourceRow {
  return {
    key: `video-${episode.guid || episode.videoId || index}`,
    title: episode.title,
    subtitle: [episode.sc, episode.length, episode.date].filter(Boolean).join(' · '),
    payload: episode,
  };
}
