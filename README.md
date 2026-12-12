# sticky note（Rust / Tauri）

轻量桌面便签，Windows x64，免安装。

原生 Rust 后端 + Svelte 5 前端，用系统 WebView2 渲染，安装包体积远小于 Electron 版本，不依赖任何第三方闭源程序。

## 功能

| 项目 | 说明 |
|---|---|
| 待办 / 已完成 | 分栏切换，单击勾选，双击编辑 |
| 拖拽排序 | 原生 HTML5 拖放，顺序持久化 |
| 便签颜色 | 便签纸 / 文字 / 界面三组，各 9 个预选色 + 取色板 + 透明度 |
| 修改历史 | 记录每次内容与颜色变化，可回看 |
| 右上角按钮 | 隐藏到托盘 → 锁定（鼠标穿透）→ 置顶（始终最前）→ 设置 |
| 导出 | 导出全部便签到 Excel（`.xlsx`） |
| 开机自启 | 设置面板内开关 |
| 字体 | 随包附带霞鹜文楷，无需系统安装 |

## 开发

需要 Rust 工具链、Node 20+、MSVC Build Tools（Windows）。

```bash
npm install
npm run tauri dev        # 开发模式
npm run check            # 前端类型检查
cd src-tauri && cargo test   # 后端单元测试
npm run tauri build      # 构建 NSIS 安装包
```

## 数据

`%APPDATA%\sticky-note\data.json`

写入采用「临时文件 + 原子重命名」，崩溃不会写出半个文件。

## 关于锁定

锁定后窗口鼠标穿透，窗口内按钮无法点击。从**托盘图标右键 → 解锁窗口**恢复。

## 许可

MIT，见 [LICENSE](LICENSE)。字体许可见 `static/fonts/OFL.txt`。
