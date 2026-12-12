<script lang="ts">
  import Icon from './Icon.svelte';

  let { version, onclose }: { version: string; onclose: () => void } = $props();
</script>

<button class="mask" type="button" aria-label="关闭" onclick={onclose}></button>

<div class="modal" role="dialog" aria-modal="true" tabindex="-1" aria-label="使用指南">
  <header>
    <h3>使用指南</h3>
    <button class="close" aria-label="关闭" onclick={onclose}><Icon name="x" size={16} /></button>
  </header>

  <div class="scroll">
    <section>
      <h4>基本操作</h4>
      <ul>
        <li>点右下角 <b>+</b> 新建便签，<b>Enter</b> 保存，<b>Shift+Enter</b> 换行，<b>Esc</b> 取消</li>
        <li><b>双击</b>便签文字进入编辑；点左侧方框标记完成</li>
        <li>按住便签上下<b>拖动</b>可调整顺序</li>
        <li>悬停便签显示右侧按钮：详情 / 历史、删除</li>
        <li>顶部「待办 / 已完成」切换列表</li>
      </ul>
    </section>

    <section>
      <h4>右上角按钮</h4>
      <ul>
        <li><b>隐藏</b>：收起到系统托盘，单击托盘图标可再显示</li>
        <li><b>锁定</b>：窗口鼠标穿透，只有顶部工具条还能点；再点一次图标即解锁</li>
        <li><b>置顶</b>：窗口始终浮在其他窗口之上（图标倾斜表示已置顶）</li>
        <li><b>设置</b>：打开设置面板</li>
      </ul>
    </section>

    <section>
      <h4>设置</h4>
      <ul>
        <li>便签纸颜色、便签文字颜色、应用界面颜色各 9 个预选色，可自选颜色并调透明度</li>
        <li>显示行数：列表里每条便签最多显示几行</li>
        <li>导出到 Excel：把全部便签导出为 <code>.xlsx</code></li>
        <li>开机自启：登录 Windows 后自动启动</li>
      </ul>
    </section>

    <section>
      <h4>数据位置</h4>
      <p><code>%APPDATA%\sticky-note\data.json</code></p>
      <p class="dim">写入采用临时文件 + 原子替换，异常退出不会损坏数据。</p>
    </section>

    <p class="ver">sticky note v{version}</p>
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
    z-index: 60;
  }
  .modal {
    position: fixed;
    inset: 12px;
    margin: auto;
    max-width: 340px;
    max-height: calc(100vh - 24px);
    background: var(--sn-surface);
    border: 1px solid rgba(150, 150, 150, 0.22);
    color: var(--sn-fg);
    border-radius: 10px;
    display: flex;
    flex-direction: column;
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.5);
    z-index: 61;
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
    font-size: 12px;
    line-height: 1.65;
  }
  section {
    margin-bottom: 14px;
  }
  h4 {
    margin: 0 0 5px;
    font-size: 12px;
    font-weight: 500;
    color: var(--sn-fg);
  }
  ul {
    margin: 0;
    padding-left: 16px;
    color: var(--sn-dim);
  }
  li {
    margin-bottom: 3px;
  }
  b {
    color: var(--sn-fg);
    font-weight: 500;
  }
  code {
    background: rgba(0, 0, 0, 0.25);
    padding: 1px 4px;
    border-radius: 3px;
    font-size: 11px;
  }
  p {
    margin: 2px 0;
    color: var(--sn-dim);
  }
  .dim {
    opacity: 0.7;
    font-size: 11px;
  }
  .ver {
    text-align: center;
    margin-top: 16px;
    opacity: 0.5;
  }
</style>
