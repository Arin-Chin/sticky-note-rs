<script lang="ts">
  import type { Note } from '../types';
  import { fmtTime } from '../types';
  import Icon from './Icon.svelte';

  let { note, onclose }: { note: Note; onclose: () => void } = $props();
</script>

<button
  class="mask"
  type="button"
  aria-label="关闭"
  onclick={onclose}></button>
  <div class="modal" role="dialog" aria-modal="true" tabindex="-1" aria-label="修改历史">
    <header>
      <h3>修改历史</h3>
      <button class="close" aria-label="关闭" onclick={onclose}><Icon name="x" size={16} /></button>
    </header>
    <div class="list">
      {#each [...note.history].reverse() as h (h.at)}
        <div class="row">
          <div class="time">{fmtTime(h.at)}</div>
          {#if h.oldContent !== h.newContent}
            <div class="change"><span class="old">{h.oldContent || '（空）'}</span><span class="arrow">→</span><span class="new">{h.newContent || '（空）'}</span></div>
          {/if}
          {#if h.oldColor !== h.newColor}
            <div class="colors">
              <span class="chip" style="background:{h.oldColor}"></span>
              <span class="arrow">→</span>
              <span class="chip" style="background:{h.newColor}"></span>
            </div>
          {/if}
        </div>
      {/each}
    </div>
  </div>

<style>
  .mask {
    position: fixed;
    inset: 0;
    background: rgba(0, 0, 0, 0.45);
    border: none;
    padding: 0;
    cursor: default;
    z-index: 50;
  }
  .modal {
    position: fixed;
    inset: 12px;
    margin: auto;
    max-width: 320px;
    background: var(--sn-surface);
    border: 1px solid rgba(150, 150, 150, 0.22);
    color: var(--sn-fg);
    border-radius: 10px;
    width: 100%;
    max-height: 100%;
    display: flex;
    flex-direction: column;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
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
  .list {
    overflow-y: auto;
    padding: 8px 12px 12px;
  }
  .row {
    padding: 6px 0;
    border-bottom: 1px solid rgba(150, 150, 150, 0.12);
    font-size: 12px;
  }
  .row:last-child {
    border-bottom: none;
  }
  .time {
    color: var(--sn-dim);
    font-size: 11px;
    margin-bottom: 3px;
  }
  .change {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    word-break: break-word;
  }
  .old {
    opacity: 0.55;
    text-decoration: line-through;
  }
  .new {
    color: var(--sn-fg);
  }
  .arrow {
    color: var(--sn-dim);
  }
  .colors {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .chip {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    border: 1px solid rgba(150, 150, 150, 0.4);
    display: inline-block;
  }
</style>
