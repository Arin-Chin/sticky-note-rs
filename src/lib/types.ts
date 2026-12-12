export type HistoryEntry = {
  at: number;
  oldContent: string;
  newContent: string;
  oldColor: string;
  newColor: string;
};

export type Note = {
  id: string;
  content: string;
  color: string;
  done: boolean;
  createdAt: number;
  updatedAt: number;
  order: number;
  history: HistoryEntry[];
};

export type WindowState = { x: number; y: number; width: number; height: number };

export type Settings = {
  paperColor: string;
  textColor: string;
  uiColor: string;
  opacity: number;
  maxLines: number;
  backgroundImage: string | null;
  backgroundColor: string | null;
  alwaysOnTop: boolean;
  locked: boolean;
  autoLaunch: boolean;
  window: WindowState;
};

export type AppData = {
  version: number;
  notes: Note[];
  settings: Settings;
};

/** 便签纸/文字/界面三组预选色，与原程序一致的数量与顺序 */
export const PAPER_PRESETS = [
  { name: '默认深灰', color: '#2d2d2d' },
  { name: '纯黑', color: '#1a1a1a' },
  { name: '纯白', color: '#ffffff' },
  { name: '米黄', color: '#fdf6e3' },
  { name: '鹅黄', color: '#fff9c4' },
  { name: '淡绿', color: '#c8e6c9' },
  { name: '淡蓝', color: '#bbdefb' },
  { name: '淡粉', color: '#f8bbd0' },
  { name: '淡紫', color: '#d1c4e9' }
];

export const FONT_PRESETS = [
  { name: '白色', color: '#ffffff' },
  { name: '黑色', color: '#1a1a1a' },
  { name: '红色', color: '#ff6b6b' },
  { name: '橙色', color: '#ff9f43' },
  { name: '黄色', color: '#feca57' },
  { name: '绿色', color: '#1dd1a1' },
  { name: '蓝色', color: '#54a0ff' },
  { name: '紫色', color: '#a29bfe' },
  { name: '品红', color: '#e056fd' }
];

export const UI_PRESETS = [
  { name: '默认白', color: '#ffffff' },
  { name: '浅灰', color: '#c8c8c8' },
  { name: '深灰', color: '#8a8a8a' },
  { name: '纯黑', color: '#1a1a1a' },
  { name: '蓝色', color: '#54a0ff' },
  { name: '绿色', color: '#1dd1a1' },
  { name: '橙黄', color: '#feca57' },
  { name: '红色', color: '#ff6b6b' },
  { name: '紫色', color: '#a29bfe' }
];

export function hexToRgba(hex: string, alpha: number): string {
  const h = hex.replace('#', '');
  const full = h.length === 3 ? h.split('').map((c) => c + c).join('') : h;
  const n = parseInt(full, 16);
  if (Number.isNaN(n)) return `rgba(45,45,45,${alpha})`;
  return `rgba(${(n >> 16) & 255},${(n >> 8) & 255},${n & 255},${alpha})`;
}

export function fmtTime(ms: number): string {
  const d = new Date(ms);
  const p = (v: number) => String(v).padStart(2, '0');
  return `${d.getFullYear()}/${p(d.getMonth() + 1)}/${p(d.getDate())} ${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
}
