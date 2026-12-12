import { invoke } from '@tauri-apps/api/core';
import { writable, get } from 'svelte/store';
import type { AppData, Note, Settings } from './types';
import { hexToRgba } from './types';

/** Tauri 的 reject 值可能是字符串，也可能是结构化对象；统一转成可读文本 */
export function errText(e: unknown): string {
  if (typeof e === 'string') return e;
  if (e instanceof Error) return e.message;
  try {
    return JSON.stringify(e);
  } catch {
    return String(e);
  }
}

export const data = writable<AppData | null>(null);
export const toast = writable<string>('');

let toastTimer: number | undefined;
export function showToast(msg: string) {
  toast.set(msg);
  clearTimeout(toastTimer);
  toastTimer = window.setTimeout(() => toast.set(''), 2600);
}

export async function load() {
  try {
    const d = await invoke<AppData>('get_data');
    data.set(d);
    applyTheme(d.settings);
  } catch (e) {
    showToast(errText(e));
  }
}

export function applyTheme(s: Settings) {
  const root = document.documentElement;
  root.style.setProperty('--sn-paper', hexToRgba(s.paperColor, s.opacity));
  root.style.setProperty('--sn-text', s.textColor);
  root.style.setProperty('--sn-ui', s.uiColor);
  root.style.setProperty('--sn-lines', String(s.maxLines));
  if (s.backgroundColor) root.style.setProperty('--sn-bg-color', s.backgroundColor);
  else root.style.removeProperty('--sn-bg-color');
}

async function run<T>(cmd: string, args?: Record<string, unknown>): Promise<AppData | null> {
  try {
    const d = await invoke<AppData>(cmd, args);
    data.set(d);
    return d;
  } catch (e) {
    showToast(errText(e));
    return null;
  }
}

export const actions = {
  add: (content: string, color: string) => run('add_note', { content, color }),
  update: (id: string, content: string, color: string) => run('update_note', { id, content, color }),
  toggleDone: (id: string) => run('toggle_done', { id }),
  remove: (id: string) => run('delete_note', { id }),
  move: (id: string, targetIndex: number) => run('move_note', { id, targetIndex }),

  async saveSettings(patch: Partial<Settings>) {
    const cur = get(data);
    if (!cur) return;
    const next: Settings = { ...cur.settings, ...patch };
    applyTheme(next);
    await run('save_settings', { settings: next });
  },

  async setAlwaysOnTop(on: boolean) {
    await invoke('set_always_on_top', { on }).catch((e) => showToast(errText(e)));
    await actions.saveSettings({ alwaysOnTop: on });
    return on;
  },

  async setLocked(locked: boolean) {
    await invoke('set_locked', { locked }).catch((e) => showToast(errText(e)));
    await actions.saveSettings({ locked });
    return locked;
  },

  hide: () => invoke('hide_window').catch((e) => showToast(errText(e))),

  async exportExcel() {
    try {
      const path = await invoke<string>('export_excel');
      showToast(`已导出：${path}`);
    } catch (e) {
      showToast(errText(e));
    }
  }
};

/** 便签按 order 排序后的视图 */
export function sorted(notes: Note[]): Note[] {
  return [...notes].sort((a, b) => a.order - b.order);
}
