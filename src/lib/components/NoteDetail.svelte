<script lang="ts">
  import type { Note } from '../types';
  import { fmtTime } from '../types';
  import Icon from './Icon.svelte';

  let { note, onclose }: { note: Note; onclose: () => void } = $props();
</script>

<button class="mask" type="button" aria-label="关闭" onclick={onclose}></button>

<div class="modal" role="dialog" aria-modal="true" tabindex="-1" aria-label="便签详情">
  <header>
    <h3>便签详情</h3>
    <button class="close" aria-label="关闭" onclick={onclose}><Icon name="x" size={16} /></button>
  </header>

  <div class="scroll">
    <div class="sec">
      <div class="label">内容</div>
      <div class="content">{note.content || '（空便签）'}</div>
    </div>

    <div class="meta">
      <div><span class="k">状态</span>{note.done ? '已完成' : '待办'}</div>
      <div><span class="k">颜色</span><span class="chip" style="background:{note.color}"></span>{note.color}</div>
      <div><span class="k">创建</span>{fmtTime(note.createdAt)}</div>
      <div><span class="k">修改</span>{fmtTime(note.updatedAt)}</div>
    </div>

    <div class="sec">
      <div class="label">修改历史（{note.history.length}）</div>
      {#if note.history.length}
        {#each [...note.history].reverse() as h (h.at + h.newContent)}
          <div class="row">
            <div class="time">{fmtTime(h.at)}</div>
            {#if h.oldContent !== h.newContent}
              <div class="change">
                <span class="old">{h.oldContent || '（空）'}</span>
                <span class="arrow">→</span>
                <span class="new">{h.newContent || '（空）'}</span>
              </div>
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
      {:else}
        <div class="none">还没有修改记录</div>
      {/if}
    </div>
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
    max-height: calc(100vh - 24px);
    background: var(--sn-surface);
    border: 1px solid rgba(150, 150, 150, 0.22);
    color: var(--sn-fg);
    border-radius: 10px;
    display: flex;
    flex-direction: column;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
    z-index: 51;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 10px 12px;
    border-bottom: 1px solid rgba(150, 150, 150, 0.18);
    flex-shrink: 0;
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
    overflow-y: auto;
    padding: 12px;
  }
  .sec {
    margin-bottom: 12px;
  }
  .label {
    color: var(--sn-dim);
    font-size: 11px;
    margin-bottom: 6px;
  }
  .content {
    font-size: 13px;
    line-height: 20px;
    white-space: pre-wrap;
    word-break: break-word;
    background: rgba(0, 0, 0, 0.18);
    border-radius: 6px;
    padding: 8px;
  }
  .meta {
    font-size: 11px;
    color: var(--sn-dim);
    display: grid;
    gap: 3px;
    margin-bottom: 14px;
  }
  .meta > div {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .k {
    width: 32px;
    opacity: 0.7;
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
  .colors {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 4px;
  }
  .arrow {
    color: var(--sn-dim);
  }
  .chip {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    border: 1px solid rgba(150, 150, 150, 0.4);
    display: inline-block;
  }
  .none {
    font-size: 12px;
    color: var(--sn-dim);
    opacity: 0.75;
  }
</style>
