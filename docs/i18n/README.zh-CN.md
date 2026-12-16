<h1 align="center"><img src="../../docs/media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia · 显境</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/stargazers"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../../docs/quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../../docs/licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <b>简体中文</b> · <a href="../../docs/i18n/README.zh-TW.md">繁體中文</a> · <a href="../../docs/i18n/README.ja.md">日本語</a> · <a href="../../docs/i18n/README.ko.md">한국어</a> · <a href="../../docs/i18n/README.es.md">Español</a> · <a href="../../docs/i18n/README.fr.md">Français</a> · <a href="../../docs/i18n/README.pt-BR.md">Português (BR)</a> · <a href="../../docs/i18n/README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">用自己的 Codex 账号，在 Blender 里从一张参考图搭建可编辑的三维场景。走进空间，点选需要修改的物体，再用自由视图和摄影机视图一起检查运镜。</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 下载</b></a> · <a href="../../docs/quickstart.md">安装与连接</a> · <a href="../../docs/architecture.md">技术架构</a> · <a href="../../docs/benchmarks/README.md">性能研究</a></p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4"><img src="../../docs/media/intro.gif" width="820" alt="Enargeia · 显境 开场动画"></a><br><sub>开场预览由更名后的启动页 HTML 和 CSS 渲染 · <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/download/v1.0.0/intro.mp4">下载 MP4</a></sub></p>

## 为什么叫「显境」？

古希腊修辞学用 [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) 形容一种表达的力量，让人听见描述，眼前便有了画面。「镜头掠过岛台边缘，一排胡桃木柜门渐渐映入眼帘。」在显境里，你可以给这句话配一张参考图，搭出空间，亲自试一遍这个镜头。

## 从参考图到成片

<p align="center"><a href="../../docs/media/README.md"><img src="../../docs/media/dual-view.gif" width="940" alt="Kitchen-A · 检查运镜 · 0.1.11 RC6H2"></a><br><sub>Kitchen-A　/　Shot.01　·　0.1.11 RC6H2　·　GIF 12 fps</sub></p>

**01　搭建空间**<br>
新建项目或打开工程副本，附上参考图，补充已知尺寸。进入场景漫游，核对尺度与进深。单张照片看不见的部分需要人工判断。

**02　选中返工**<br>
点选柜门，引用当前视图，描述想要的效果。确认对象与操作后再写入。重启后可以继续原来的对话，也可以为运镜单开一个会话。

> 只把选中的这扇柜门调成更深的胡桃木色。粗糙度、其他材质和摄影机都保持不变。

**03　检查运镜**<br>
保存起止机位或直接描述运动。拖动焦距、逐帧检查时间轴，同时观察场景和构图。流畅模式跟随时间，逐帧模式等每一帧显示完成。

**04　输出成片**<br>
先试渲关键帧，再把工程快照加入队列。继续修改场景不会改变排队时的快照。支持 PNG 序列、无声 H.264 MP4 或 MOV。

<p align="center"><img src="../../docs/media/output.gif" width="640" alt="Kitchen-A · 输出成片"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 开始第一个镜头

运行环境为 Windows x64 和 WebView2。Blender 需单独安装。智能修改需登录本机 Codex 并配置 MCP for Blender。视频处理需要支持 libx264 的 FFmpeg 和 ffprobe。

场景在本机运行。使用 Codex 时，提示词、选中的素材与场景上下文可能通过你的账号发送至服务端，讨论模式也一样。建议先备份，逐项检查修改。

软件界面支持简体中文和英文。上方语言入口切换的是项目指南。Codex 官方侧栏自动归组仍待验证。

[安装与连接](../../docs/quickstart.md) · [Windows 下载](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 技术架构

界面使用 React 19 和 TypeScript，运行于 Tauri 2。Rust 端核对操作目标并管理 SQLite 资料库。与工作台配对的 Blender 进程计算场景，独立渲染进程按队列中的快照输出。

[技术架构](../../docs/architecture.md) · [工程实践](../../docs/field-notes.md) · [在 Windows 上构建](../../docs/build.md) · [数据处理](../../docs/data-handling.md)

## 性能研究

历史版本 0.1.11 RC6H2 在 Windows、RTX 3060、双路各 960 × 540、24 fps 时间轴下，首次和重复播放分别达到每秒 23.900 和 23.967 组画面变化，混合负载下降至 12.667 组。这些数字尚未在 v1.0.0 安装包上复测。

![录屏对首次和重复播放的影响](../../docs/benchmarks/playback.svg)

历史验收共 109 项，通过 70 项，进行中 27 项，待复测 6 项，失败 2 项，阻塞 4 项。大场景漫游和高延迟下的暂停对齐仍有限制。

[性能研究](../../docs/benchmarks/README.md) · [CSV](../../docs/benchmarks/playback.csv) · [已知问题](../../docs/known-issues.md)

## 参与贡献 · 安全报告

[参与贡献](../../CONTRIBUTING.md) · [安全报告](../../SECURITY.md) · [Roadmap](../../docs/roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

独立自研的桌面端代码采用 MIT，Blender 端的 Python 组件采用 GPL-3.0-or-later。第三方组件保留各自许可。 [许可与致谢](../../docs/licensing.md)

[五羊咩咩成](https://orcid.org/0009-0007-7914-0207)独立开发，与 Blender 基金会和 OpenAI 无隶属关系。
