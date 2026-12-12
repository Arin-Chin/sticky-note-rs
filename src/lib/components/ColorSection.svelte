<script lang="ts">
  import { hexToRgba } from '../types';

  let {
    title,
    presets,
    value,
    onapply
  }: {
    title: string;
    presets: { name: string; color: string }[];
    value: { hex: string; alpha: number };
    onapply: (hex: string, alpha: number) => void;
  } = $props();
</script>

<div class="sec">
  <span class="title">{title}</span>
  <div class="swatches">
    {#each presets as p (p.color)}
      <button
        class="sw"
        class:on={p.color.toLowerCase() === value.hex.toLowerCase()}
        style="background:{p.color}"
        title="{p.name} {p.color}"
        aria-label="{p.name} {p.color}"
        onclick={() => onapply(p.color, value.alpha)}></button>
    {/each}
  </div>
  <div class="row">
    <input
      type="color"
      value={value.hex}
      oninput={(e) => onapply(e.currentTarget.value, value.alpha)}
      aria-label="{title}取色板" />
    <input
      type="range"
      min="0"
      max="100"
      value={Math.round(value.alpha * 100)}
      oninput={(e) => onapply(value.hex, Number(e.currentTarget.value) / 100)}
      aria-label="{title}透明度" />
    <span class="alpha">{Math.round(value.alpha * 100)}%</span>
  </div>
  <div class="val">{hexToRgba(value.hex, value.alpha)}</div>
</div>

<style>
  .sec {
    margin-bottom: 12px;
  }
  .title {
    display: block;
    color: var(--sn-dim);
    font-size: 11px;
    margin-bottom: 6px;
  }
  .swatches {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-bottom: 8px;
  }
  .sw {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    cursor: pointer;
    border: 2px solid transparent;
    box-sizing: border-box;
    padding: 0;
    transition: transform 0.15s, border-color 0.15s;
  }
  .sw:hover {
    transform: scale(1.12);
  }
  .sw.on {
    border-color: var(--sn-fg);
    box-shadow: 0 0 6px rgba(150, 150, 150, 0.4);
  }
  .row {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-bottom: 6px;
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
    flex: 1;
    min-width: 0;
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
  .alpha {
    width: 36px;
    text-align: right;
    color: var(--sn-dim);
    font-variant-numeric: tabular-nums;
    font-size: 11px;
  }
  .val {
    font-family: ui-monospace, SFMono-Regular, Menlo, monospace;
    font-size: 11px;
    color: var(--sn-dim);
    letter-spacing: 0.2px;
  }
</style>
