<script lang="ts">
  import type { Note } from '../types';
  import { fmtTime } from '../types';
  import { tick } from 'svelte';
  import Icon from './Icon.svelte';

  let {
    note,
    onsave,
    ontoggle,
    ondelete,
    onhistory,
    ondragstart,
    ondragover,
    ondrop
  }: {
    note: Note;
    onsave: (id: string, content: string, color: string) => void;
    ontoggle: (id: string) => void;
    ondelete: (id: string) => void;
    onhistory: (note: Note) => void;
    ondragstart: (e: DragEvent, id: string) => void;
    ondragover: (e: DragEvent) => void;
    ondrop: (e: DragEvent, id: string) => void;
  } = $props();

  let editing = $state(false);
  let draft = $state('');
  let focused = $state<HTMLTextAreaElement | null>(null);

  async function beginEdit() {
    draft = note.content;
    editing = true;
    // 等 DOM 更新后再聚焦，否则 bind:this 还是 null，键盘输入收不到
    await tick();
    focused?.focus();
    focused?.setSelectionRange(draft.length, draft.length);
    autoGrow();
  }

  function autoGrow() {
    if (!focused) return;
    focused.style.height = 'auto';
    const lh = 20;
    const max = lh * 8;
    focused.style.height = Math.min(focused.scrollHeight, max) + 'px';
  }

  function commit() {
    if (!editing) return;
    editing = false;
    if (draft !== note.content) onsave(note.id, draft, note.color);
  }

  function cancel() {
    editing = false;
    draft = note.content;
  }
</script>

<div
  class="item"
  class:done={note.done}
  draggable={!editing}
  ondragstart={(e) => ondragstart(e, note.id)}
  ondragover={ondragover}
  ondrop={(e) => ondrop(e, note.id)}
  role="listitem">
  <button
    class="check"
    class:on={note.done}
    title={note.done ? '标记为待办' : '标记为已完成'}
    aria-label={note.done ? '标记为待办' : '标记为已完成'}
    onclick={() => ontoggle(note.id)}>
    {#if note.done}<Icon name="check" size={12} />{/if}
  </button>

  <div class="body">
    {#if editing}
      <!-- svelte-ignore a11y_autofocus -->
      <textarea
        bind:this={focused}
        bind:value={draft}
        rows="1"
        oninput={autoGrow}
        onblur={commit}
        onkeydown={(e) => {
          // 输入法组词时的 Enter/Esc 属于选词，不能当作保存/取消
          if (e.isComposing || (e as KeyboardEvent).keyCode === 229) return;
          if (e.key === 'Escape') {
            e.preventDefault();
            cancel();
          } else if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            commit();
          }
        }}></textarea>
    {:else}
      <div
        class="text"
        style="-webkit-line-clamp:var(--sn-lines,3)"
        role="button"
        tabindex="0"
        onclick={beginEdit}
        onkeydown={(e) => e.key === 'Enter' && beginEdit()}>{note.content || '（空便签）'}</div
      >
    {/if}
  </div>

  <div class="tools">
    <button class="tbtn" title="详情与修改历史" aria-label="详情与修改历史" onclick={() => onhistory(note)}>
      <Icon name="clock" size={14} />
    </button>
    <button class="tbtn del" title="删除" aria-label="删除" onclick={() => ondelete(note.id)}>
      <Icon name="trash" size={14} />
    </button>
  </div>
</div>

<style>
  .item {
    display: flex;
    align-items: flex-start;
    gap: 8px;
    padding: 6px 4px 6px 2px;
    border-radius: 6px;
    cursor: default;
  }
  .item:hover {
    background: rgba(150, 150, 150, 0.1);
  }
  .check {
    flex-shrink: 0;
    width: 16px;
    height: 16px;
    margin-top: 3px;
    border-radius: 4px;
    border: 1.5px solid var(--sn-dim);
    background: transparent;
    color: #fff;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    padding: 0;
    transition: background 0.15s, border-color 0.15s;
  }
  .check:hover {
    border-color: var(--sn-text);
  }
  .check.on {
    background: color-mix(in srgb, var(--sn-text) 70%, transparent);
    border-color: transparent;
    color: var(--sn-paper-solid, #2d2d2d);
  }
  .body {
    flex: 1;
    min-width: 0;
  }
  .text {
    margin: 0;
    color: var(--sn-text);
    font-size: 14px;
    line-height: 20px;
    display: -webkit-box;
    -webkit-box-orient: vertical;
    overflow: hidden;
    word-break: break-word;
    cursor: text;
  }
  .done .text {
    opacity: 0.55;
    text-decoration: line-through;
  }
  textarea {
    width: 100%;
    box-sizing: border-box;
    resize: none;
    border: none;
    outline: none;
    background: transparent;
    color: var(--sn-text);
    font: inherit;
    font-size: 14px;
    line-height: 20px;
    padding: 0;
    overflow-y: auto;
  }
  .tools {
    display: flex;
    gap: 2px;
    opacity: 0;
    transition: opacity 0.15s;
  }
  .item:hover .tools {
    opacity: 1;
  }
  .tbtn {
    width: 20px;
    height: 20px;
    border: none;
    background: none;
    color: var(--sn-dim);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 4px;
    padding: 0;
  }
  .tbtn:hover {
    background: rgba(150, 150, 150, 0.22);
    color: var(--sn-text);
  }
  .tbtn.del:hover {
    color: #e74c3c;
  }
</style>
