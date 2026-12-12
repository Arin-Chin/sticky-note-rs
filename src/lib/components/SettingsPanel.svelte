<script lang="ts">
  import type { Settings } from '../types';
  import { PAPER_PRESETS, FONT_PRESETS, UI_PRESETS } from '../types';
  import Icon from './Icon.svelte';
  import ColorSection from './ColorSection.svelte';

  let {
    settings,
    onsave,
    onexport,
    onguide,
    onautolaunch,
    onclose
  }: {
    settings: Settings;
    onsave: (patch: Partial<Settings>) => void;
    onexport: () => void;
    onguide: () => void;
    onautolaunch: (on: boolean) => void;
    onclose: () => void;
  } = $props();
  function onGuideClick() {
    onguide();
  }
</script>

<button
  class="mask"
  type="button"
  aria-label="关闭"
  onclick={onclose}></button>
  <div class="panel" role="dialog" aria-modal="true" tabindex="-1" aria-label="设置">
    <header>
      <h3>设置</h3>
      <button class="close" aria-label="关闭" onclick={onclose}><Icon name="x" size={16} /></button>
    </header>

    <div class="scroll">
      <ColorSection
        title="便签纸颜色"
        presets={PAPER_PRESETS}
        value={{ hex: settings.paperColor, alpha: settings.opacity }}
        onapply={(hex, alpha) => onsave({ paperColor: hex, opacity: alpha })} />

      <ColorSection
        title="便签文字颜色"
        presets={FONT_PRESETS}
        value={{ hex: settings.textColor, alpha: 1 }}
        onapply={(hex) => onsave({ textColor: hex })} />

      <ColorSection
        title="应用界面颜色"
        presets={UI_PRESETS}
        value={{ hex: settings.uiColor, alpha: 1 }}
        onapply={(hex) => onsave({ uiColor: hex })} />

      <div class="sec">
        <label for="bg-color">背景色</label>
        <div class="row">
          <input
            id="bg-color"
            type="color"
            value={settings.backgroundColor ?? '#2d2d2d'}
            oninput={(e) => onsave({ backgroundColor: e.currentTarget.value })} />
          <button class="link" onclick={() => onsave({ backgroundColor: null })}>清除</button>
        </div>
      </div>

      <div class="sec">
        <label for="max-lines">显示行数：{settings.maxLines}</label>
        <input
          id="max-lines"
          type="range"
          min="1"
          max="10"
          value={settings.maxLines}
          oninput={(e) => onsave({ maxLines: Number(e.currentTarget.value) })} />
      </div>

      <div class="split"></div>

      <button class="menu-item" onclick={onexport}>
        <Icon name="download" size={16} /><span>导出到 Excel</span>
      </button>
      <button class="menu-item" onclick={onGuideClick}>
        <Icon name="book" size={16} /><span>使用指南</span>
      </button>
      <button class="menu-item" onclick={() => onautolaunch(!settings.autoLaunch)}>
        <Icon name="power" size={16} /><span>开机自启：{settings.autoLaunch ? '已开启' : '已关闭'}</span>
      </button>
      <div class="about">
        <p>sticky note · Tauri + Svelte</p>
        <p class="dim">数据保存在 %APPDATA%\sticky-note\data.json</p>
      </div>
    </div>
  </div>

<style>
  .mask {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.35);
    border: none;
    padding: 0;
    cursor: default;
    z-index: 40;
  }
  .panel {
    position: fixed;
    top: 0;
    right: 0;
    bottom: 0;
    z-index: 41;
    width: min(260px, 100%);
    background: var(--sn-surface);
    color: var(--sn-fg);
    border-left: 1px solid rgba(150, 150, 150, 0.2);
    display: flex;
    flex-direction: column;
    box-shadow: -8px 0 24px rgba(0, 0, 0, 0.35);
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px;
    border-bottom: 1px solid rgba(150, 150, 150, 0.18);
  }
  h3 {
    margin: 0;
    font-size: 13px;
    font-weight: 500;
  }
  .close {
    border: none;
    background: none;
    color: inherit;
    cursor: pointer;
    padding: 2px;
    display: flex;
    border-radius: 4px;
  }
  .close:hover {
    background: rgba(150, 150, 150, 0.2);
  }
  .scroll {
    flex: 1;
    overflow-y: auto;
    padding: 12px;
  }
  .sec {
    margin-bottom: 12px;
  }
  label {
    display: block;
    color: var(--sn-dim);
    font-size: 11px;
    margin-bottom: 6px;
  }
  .row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  input[type='color'] {
    width: 34px;
    height: 22px;
    padding: 0;
    border: 1px solid rgba(150, 150, 150, 0.35);
    background: transparent;
    border-radius: 5px;
    cursor: pointer;
  }
  input[type='range'] {
    width: 100%;
    -webkit-appearance: none;
    appearance: none;
    height: 4px;
    border-radius: 2px;
    background: rgba(150, 150, 150, 0.3);
    outline: none;
  }
  input[type='range']::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 13px;
    height: 13px;
    border-radius: 50%;
    background: #54a0ff;
    cursor: pointer;
    border: 1px solid #fff;
  }
  .link {
    border: none;
    background: none;
    color: var(--sn-dim);
    cursor: pointer;
    font-size: 11px;
    padding: 0;
    text-decoration: underline;
  }
  .link:hover {
    color: var(--sn-fg);
  }
  .split {
    height: 1px;
    background: rgba(150, 150, 150, 0.22);
    margin: 12px 0;
  }
  .menu-item {
    display: flex;
    align-items: center;
    gap: 8px;
    width: 100%;
    padding: 8px;
    border: none;
    border-radius: 6px;
    background: none;
    color: var(--sn-dim);
    cursor: pointer;
    font-size: 12px;
    text-align: left;
    font-family: inherit;
  }
  .menu-item:hover {
    background: rgba(150, 150, 150, 0.18);
    color: var(--sn-fg);
  }
  .about {
    margin-top: 14px;
    font-size: 11px;
    color: var(--sn-dim);
  }
  .about p {
    margin: 2px 0;
  }
  .dim {
    opacity: 0.65;
  }
</style>
