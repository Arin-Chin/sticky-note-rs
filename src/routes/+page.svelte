<script lang="ts">
  import { onMount, tick } from 'svelte';
  import { listen } from '@tauri-apps/api/event';
  import Icon from '$lib/components/Icon.svelte';
  import NoteItem from '$lib/components/NoteItem.svelte';
  import NoteDetail from '$lib/components/NoteDetail.svelte';
  import GuideModal from '$lib/components/GuideModal.svelte';
  import SettingsPanel from '$lib/components/SettingsPanel.svelte';
  import { data, actions, load, sorted, toast, showToast, applyTheme, errText } from '$lib/store';
  import type { Note, Settings } from '$lib/types';

  type Tab = 'todo' | 'done';

  let tab = $state<Tab>('todo');
  let showSettings = $state(false);
  let historyNote = $state<Note | null>(null);
  let adding = $state(false);
  let addText = $state('');
  let addInput = $state<HTMLTextAreaElement | null>(null);
  let dragId = $state<string | null>(null);
  let showGuide = $state(false);
  let version = $state('0.1.0');

  const notes = $derived(sorted($data?.notes ?? []));
  const todo = $derived(notes.filter((n) => !n.done));
  const done = $derived(notes.filter((n) => n.done));
  const visible = $derived(tab === 'todo' ? todo : done);

  onMount(async () => {
    await load();

    try {
      const { getVersion } = await import('@tauri-apps/api/app');
      version = await getVersion();
    } catch {
      /* 取不到就显示默认值 */
    }
    // 托盘「解锁窗口」同步回前端状态
    await listen<boolean>('lock-changed', async (e) => {
      await actions.saveSettings({ locked: e.payload === false ? false : true });
      if ($data) applyTheme($data.settings);
    });
  });

  /** 无边框窗口拖拽：除控件与便签行外，按住窗口任意处即可拖动 */
  async function startDrag(e: MouseEvent) {
    if (e.button !== 0) return;
    const path = e.composedPath() as Element[];
    const blocked = path.some((n) => {
      if (!(n instanceof Element)) return false;
      if (['BUTTON', 'INPUT', 'TEXTAREA', 'A', 'SVG', 'PATH'].includes(n.tagName)) return true;
      // 便签行内部保留给 HTML5 拖拽排序
      return n.classList.contains('item');
    });
    if (blocked) return;
    try {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      await getCurrentWindow().startDragging();
    } catch (err) {
      showToast(errText(err));
    }
  }

  async function startAdd() {
    adding = true;
    addText = '';
    // 等 textarea 真正挂载后再聚焦
    await tick();
    addInput?.focus();
  }

  async function submitAdd() {
    const text = addText.trim();
    adding = false;
    addText = '';
    if (!text) return;
    const color = $data?.settings.textColor ?? '#ffffff';
    await actions.add(text, color);
  }

  function onDragStart(e: DragEvent, id: string) {
    dragId = id;
    e.dataTransfer?.setData('text/plain', id);
    if (e.dataTransfer) e.dataTransfer.effectAllowed = 'move';
  }

  function onDragOver(e: DragEvent) {
    e.preventDefault();
    if (e.dataTransfer) e.dataTransfer.dropEffect = 'move';
  }

  async function onDrop(e: DragEvent, targetId: string) {
    e.preventDefault();
    const id = dragId;
    dragId = null;
    if (!id || id === targetId) return;
    // 只在同一列表内重排：换算到整体 notes 的下标
    const all = notes;
    const from = all.findIndex((n) => n.id === id);
    const to = all.findIndex((n) => n.id === targetId);
    if (from < 0 || to < 0) return;
    await actions.move(id, to);
  }

  async function togglePin() {
    if (!$data) return;
    const on = !$data.settings.alwaysOnTop;
    await actions.setAlwaysOnTop(on);
  }

  async function toggleLock() {
    if (!$data) return;
    // 锁定后鼠标穿透，只能从托盘「解锁窗口」恢复
    await actions.setLocked(!$data.settings.locked);
    showToast('已锁定：只有顶部工具条可点，再点一次锁图标解锁');
  }

  async function exportExcel() {
    showSettings = false;
    await actions.exportExcel();
  }

  async function toggleAutoLaunch(on: boolean) {
    try {
      const { enable, disable } = await import('@tauri-apps/plugin-autostart');
      await (on ? enable() : disable());
      await actions.saveSettings({ autoLaunch: on });
    } catch (e) {
      showToast(errText(e));
    }
  }
</script>

<svelte:head>
  <title>sticky note</title>
</svelte:head>

<div class="app" onmousedown={startDrag} role="presentation">
  <nav class="bar">
    <div class="tabs" role="tablist">
      <button
        class="tab"
        class:on={tab === 'todo'}
        role="tab"
        aria-selected={tab === 'todo'}
        onclick={() => (tab = 'todo')}>
        待办<span class="count">{todo.length}</span>
      </button>
      <button
        class="tab"
        class:on={tab === 'done'}
        role="tab"
        aria-selected={tab === 'done'}
        onclick={() => (tab = 'done')}>
        已完成<span class="count">{done.length}</span>
      </button>
    </div>

    <div class="spacer"></div>

    <div class="tools">
      <button class="tbtn" title="隐藏到托盘" aria-label="隐藏到托盘" onclick={() => actions.hide()}>
        <Icon name="hide" size={16} />
      </button>
      <button
        class="tbtn"
        class:active={$data?.settings.locked}
        title={$data?.settings.locked ? '已锁定（点图标解锁）' : '锁定（鼠标穿透）'}
        aria-label="锁定"
        onclick={toggleLock}>
        <Icon name={$data?.settings.locked ? 'lock' : 'unlock'} size={16} />
      </button>
      <button
        class="tbtn pin"
        class:active={$data?.settings.alwaysOnTop}
        title={$data?.settings.alwaysOnTop ? '取消置顶' : '置顶（始终在最前）'}
        aria-label="置顶"
        onclick={togglePin}>
        <Icon name="pin" size={16} />
      </button>
      <button class="tbtn" class:active={showSettings} title="设置" aria-label="设置" onclick={() => (showSettings = !showSettings)}>
        <Icon name="gear" size={16} />
      </button>
    </div>
  </nav>

  <div class="list" role="list">
    {#each visible as note (note.id)}
      <NoteItem
        {note}
        onsave={(id, content, color) => actions.update(id, content, color)}
        ontoggle={(id) => actions.toggleDone(id)}
        ondelete={(id) => actions.remove(id)}
        onhistory={(n) => (historyNote = n)}
        ondragstart={onDragStart}
        ondragover={onDragOver}
        ondrop={onDrop} />
    {/each}

    {#if !visible.length && !adding}
      <button class="empty" onclick={startAdd}>
        {tab === 'todo' ? '点击添加第一条便签' : '还没有已完成的便签'}
      </button>
    {/if}

    {#if adding}
      <!-- svelte-ignore a11y_autofocus -->
      <textarea
        class="add"
        bind:this={addInput}
        bind:value={addText}
        placeholder="输入内容，Enter 保存"
        rows="2"
        onblur={submitAdd}
        onkeydown={(e) => {
          // 输入法组词中（keyCode 229）不提交
          if (e.isComposing || e.keyCode === 229) return;
          if (e.key === 'Enter' && !e.shiftKey) {
            e.preventDefault();
            submitAdd();
          } else if (e.key === 'Escape') {
            adding = false;
            addText = '';
          }
        }}></textarea>
    {/if}
  </div>

  {#if tab === 'todo' && !adding}
    <button class="add-btn" title="新建便签" aria-label="新建便签" onclick={startAdd}>
      <Icon name="plus" size={16} />
    </button>
  {/if}

  {#if $toast}
    <div class="toast" role="status">{$toast}</div>
  {/if}
</div>

{#if showSettings && $data}
  <SettingsPanel
    settings={$data.settings}
    onsave={(patch: Partial<Settings>) => actions.saveSettings(patch)}
    onexport={exportExcel}
    onguide={() => {
      showSettings = false;
      showGuide = true;
    }}
    onautolaunch={toggleAutoLaunch}
    onclose={() => (showSettings = false)} />
{/if}

{#if showGuide}
  <GuideModal {version} onclose={() => (showGuide = false)} />
{/if}

{#if historyNote}
  <NoteDetail note={historyNote} onclose={() => (historyNote = null)} />
{/if}

<style>
  @font-face {
    font-family: 'LXGW WenKai';
    src: url('/fonts/LXGWWenKai-Regular.ttf') format('truetype');
    font-display: swap;
  }

  :global(:root) {
    --sn-paper: rgba(45, 45, 45, 1);
    --sn-text: #ffffff;
    --sn-ui: #ffffff;
    --sn-lines: 3;
    --sn-surface: #2b2b2b;
    --sn-fg: #eaeaea;
    --sn-dim: rgba(255, 255, 255, 0.5);
    --sn-paper-solid: #2d2d2d;
  }

  :global(html, body) {
    margin: 0;
    height: 100%;
    background: transparent;
    overflow: hidden;
    font-family: 'LXGW WenKai', system-ui, -apple-system, 'Segoe UI', 'Microsoft YaHei', sans-serif;
    user-select: none;
  }

  .app {
    height: 100vh;
    display: flex;
    flex-direction: column;
    background: var(--sn-bg-color, var(--sn-paper));
    border-radius: 10px;
    overflow: hidden;
    color: var(--sn-ui);
    position: relative;
  }

  .bar {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 8px 8px 6px 10px;
    flex-shrink: 0;
  }
  .tabs {
    display: flex;
    gap: 2px;
  }
  .tab {
    border: none;
    background: none;
    color: var(--sn-ui);
    opacity: 0.55;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
    padding: 3px 7px;
    border-radius: 5px;
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .tab:hover {
    background: rgba(150, 150, 150, 0.15);
  }
  .tab.on {
    opacity: 1;
  }
  .count {
    font-size: 10px;
    opacity: 0.7;
    font-variant-numeric: tabular-nums;
  }
  .spacer {
    flex: 1;
    align-self: stretch;
    min-width: 0;
    cursor: default;
  }
  .tools {
    display: flex;
    gap: 2px;
  }
  .tbtn {
    width: 20px;
    height: 20px;
    border: none;
    background: none;
    color: var(--sn-ui);
    opacity: 0.75;
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    border-radius: 5px;
    padding: 0;
    transition: background 0.18s, opacity 0.18s, transform 0.18s;
  }
  .tbtn:hover {
    background: rgba(150, 150, 150, 0.22);
    opacity: 1;
  }
  .tbtn:active {
    transform: scale(0.92);
  }
  .tbtn.active {
    opacity: 1;
  }
  .tbtn.pin :global(svg) {
    transition: transform 0.2s ease;
  }
  .tbtn.pin.active :global(svg) {
    transform: rotate(45deg);
  }

  .list {
    flex: 1;
    overflow-y: auto;
    padding: 0 6px 8px 8px;
  }
  .list::-webkit-scrollbar {
    width: 5px;
  }
  .list::-webkit-scrollbar-thumb {
    background: rgba(150, 150, 150, 0.3);
    border-radius: 3px;
  }
  .empty {
    width: 100%;
    padding: 24px 0;
    border: none;
    background: none;
    color: var(--sn-ui);
    opacity: 0.35;
    font: inherit;
    font-size: 13px;
    cursor: pointer;
  }
  .add {
    width: 100%;
    box-sizing: border-box;
    resize: none;
    border: 1px solid rgba(150, 150, 150, 0.35);
    border-radius: 6px;
    outline: none;
    background: rgba(0, 0, 0, 0.15);
    color: var(--sn-text);
    font: inherit;
    font-size: 14px;
    line-height: 20px;
    padding: 6px 8px;
    margin-top: 4px;
  }
  .add-btn {
    position: absolute;
    right: 12px;
    bottom: 12px;
    width: 28px;
    height: 28px;
    border-radius: 50%;
    border: none;
    background: rgba(150, 150, 150, 0.25);
    color: var(--sn-ui);
    cursor: pointer;
    display: flex;
    align-items: center;
    justify-content: center;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.3);
  }
  .add-btn:hover {
    background: rgba(150, 150, 150, 0.4);
  }
  .toast {
    position: absolute;
    left: 12px;
    right: 12px;
    bottom: 48px;
    background: rgba(20, 20, 20, 0.92);
    color: #f2f2f2;
    font-size: 11px;
    padding: 7px 10px;
    border-radius: 6px;
    text-align: center;
    word-break: break-all;
    z-index: 60;
  }
</style>
