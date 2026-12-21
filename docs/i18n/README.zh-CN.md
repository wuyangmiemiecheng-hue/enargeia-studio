<h1 align="center"><img src="../media/workbench.svg" width="64" height="64" align="absmiddle" alt=""> Enargeia · 显境</h1>

<p align="center">
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio"><img alt="Stars" src="https://img.shields.io/github/stars/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=356be2"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><img alt="Downloads" src="https://img.shields.io/github/downloads/wuyangmiemiecheng-hue/enargeia-studio/total?style=flat&amp;color=168765"></a>
  <a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/wuyangmiemiecheng-hue/enargeia-studio?style=flat&amp;color=6e54cb"></a>
  <a href="../quickstart.md"><img alt="Windows x64" src="https://img.shields.io/badge/Windows-x64-0969da"></a>
  <a href="../../LICENSE"><img alt="MIT core" src="https://img.shields.io/badge/core-MIT-087f72"></a>
  <a href="../licensing.md"><img alt="GPL bridge" src="https://img.shields.io/badge/bridge-GPL--3.0%2B-4d647a"></a>
</p>

<p align="center"><a href="../../README.md">English</a> · <b>简体中文</b> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.ko.md">한국어</a> · <a href="README.es.md">Español</a> · <a href="README.fr.md">Français</a> · <a href="README.pt-BR.md">Português (BR)</a> · <a href="README.de.md">Deutsch</a></p>

<h2 align="center">Let words become visible.</h2>

<p align="center">显境是支持多种 AI 助手的 Windows 三维创作工作台。用自然语言把参考图搭成可编辑的 Blender 场景，选中物体审查修改，再设计运镜、试渲和导出。</p>

<p align="center"><a href="https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases"><b>Windows 下载</b></a> · <a href="../quickstart.md">安装与连接</a> · <a href="../architecture.md">技术架构</a> · <a href="../benchmarks/README.md">性能研究</a></p>

<p align="center"><a href="../media/README.md#opening"><img src="../media/intro.gif" width="820" alt="Enargeia · 开场动画"></a><br><sub>开场动画 · <a href="../media/README.md#opening">MP4</a></sub></p>

## 为什么叫「显境」？

古希腊修辞学用 [ἐνάργεια](https://assets.cambridge.org/97805218/44352/excerpt/9780521844352_excerpt.pdf#page=7) 形容一种表达的力量，让人听见描述，眼前便有了画面。「镜头掠过岛台边缘，一排胡桃木柜门渐渐映入眼帘。」在显境里，你可以给这句话配一张参考图，搭出空间，亲自试一遍这个镜头。

## 从参考图到成片

<p align="center"><a href="../media/README.md"><img src="../media/workspace-overview.png" width="940" alt="Enargeia 1.1 Windows 安装版实录 · Kitchen-A · Shot.01 · F060 · 31 mm"></a><br><sub>Enargeia 1.1 Windows 安装版实录 · Kitchen-A · Shot.01 · F060 · 31 mm</sub></p>

### 1.2 · 把任务书和参考素材放在一起核对

把文件夹或 ZIP 拖进聊天框，在资源管理器复制文件后按 **Ctrl+V** 粘贴，或用 **＋** 多选文件。展开分组，核对允许 Agent 读取的内容。即使还没打开 Blender，也可以先讨论资料。

> 比较 `A/notes.txt` 和 `B/notes.txt` 里的焦距。哪一个与分镜表一致？请注明各自的相对路径和参考的表格行。

在回复下方查看文件来源。预览图或摘录可能只涵盖部分内容。遇到陌生的二进制格式，可以指定偏移量和字节数读取原始数据。[文件支持、隐私与限制](chat-attachments.zh-CN.md)

### 01 · 搭建空间

先试已有镜头。打开 Kitchen-A 样例，切到「动画」，拖到第 60 帧，对照场景和摄影机构图。此步骤无需请求模型。

新建项目或打开工程副本，附上参考图，补充已知尺寸。进入场景漫游，核对尺度与进深。单张照片看不见的部分需要人工判断。

在项目中新建会话，将建模和运镜分开讨论。回到原会话即可继续先前的修改。

### 02 · 选中返工

选中高柜门板，附上当前视图。检查提案里的目标和变更范围，再确认写入。

> 只把选中的门板改成橄榄绿。保留门缝、厚度、粗糙度和机位。

<p align="center"><a href="../media/README.md"><img src="../media/finish-comparison.gif" width="840" alt="Shot.01 · F060 · Oak → Olive　/　Kitchen-A 与 Kitchen-B 的预制对照渲染，展示同一帧从橡木色到橄榄绿的变化。"></a><br><sub>Shot.01 · F060 · Oak → Olive　/　Kitchen-A 与 Kitchen-B 的预制对照渲染，展示同一帧从橡木色到橄榄绿的变化。</sub></p>

### 03 · 检查运镜

保存起止机位或直接描述运动。拖动焦距、逐帧检查时间轴，同时观察场景和构图。流畅模式跟随时间，逐帧模式等每一帧显示完成。

设计整段运镜前，取消物体选择并移除针对单个物体的附件，避免把这次请求限定到刚才的柜门。

> 另建一个镜头，让摄影机在 5 秒内向右平移 35 厘米，保持水平，岛台始终留在画面内。

<p align="center"><a href="../media/README.md"><img src="../media/lens-preview.gif" width="840" alt="Shot.01 · 24 → 50 → 24 mm　/　Blender 固定机位焦距演示。注意柜门边缘如何随视角变化进出画面。"></a><br><sub>Shot.01 · 24 → 50 → 24 mm　/　Blender 固定机位焦距演示。注意柜门边缘如何随视角变化进出画面。</sub></p>

### 04 · 输出成片

先试渲关键帧，再把工程快照加入队列。继续修改场景不会改变排队时的快照。支持 PNG 序列、无声 H.264 MP4 或 MOV。

<p align="center"><img src="../media/output.gif" width="640" alt="Kitchen-A · 输出成片"><br><sub>Kitchen-A　·　0.1.11 RC6H2　·　GIF 10 fps　/　H.264 24 fps　·　5 s</sub></p>

## 支持的 Agent

<p align="center"><a href="../agent-compatibility.md"><img src="../media/agent-clients.svg" width="460" alt="Codex · Claude Code"></a></p>

- **Codex** · [1.0.0](../agent-compatibility.md) — 已在 Windows 上实测项目会话、选中物体返工与续聊。官方客户端侧栏自动归组仍待验证。
- **Claude Code** — 内置适配器。先登录本机客户端，检测连接后在「会话历史」中新建 Claude Code 会话。发送前确认使用当前账号及计费渠道。完整实机流程仍待验证。

[查看各客户端支持的操作与限制](../agent-compatibility.md)

## 开始第一个镜头

在 Windows x64 上安装 WebView2 和 Blender。需要智能修改时，登录所选客户端并配置 MCP for Blender。视频输出需要带 libx264 的 FFmpeg 和 ffprobe。

1.1 的标题栏与窗口按钮跟随深浅主题。打开「设置 → 连接设置」即可检查工具，左侧仍能切回外观、播放和存储。在「关于」中可手动检查 GitHub 正式版。

![深色窗口控制按钮](../media/titlebar-dark.png)
![浅色窗口控制按钮](../media/titlebar-light.png)

<p align="center"><a href="../media/README.md"><img src="../media/settings-navigation.gif" width="760" alt="Enargeia 1.1 Windows 安装版实录 · 在连接设置与其他页面间切换"></a><br><sub>Enargeia 1.1 Windows 安装版实录 · 在连接设置与其他页面间切换</sub></p>

场景保存在本机。请求 AI 时，提示词、所选素材和场景上下文可能通过你的账号发往服务端，包括讨论模式。发送前检查附件，重要工程请先备份。

软件界面支持简体中文和英文。顶部语言入口切换的是项目指南。

[安装与连接](../quickstart.md) · [Windows 下载](https://github.com/wuyangmiemiecheng-hue/enargeia-studio/releases) · [MCP for Blender](https://github.com/ahujasid/mcp-for-blender)

## 技术架构

界面使用 React 19 和 TypeScript，运行于 Tauri 2。Rust 端核对操作目标并管理 SQLite 资料库。与工作台配对的 Blender 进程计算场景，独立渲染进程按队列中的快照输出。

[技术架构](../architecture.md) · [工程实践](../field-notes.md) · [在 Windows 上构建](../build.md) · [数据处理](../data-handling.md)

## 性能研究

### Windows 播放实测 · 1.0.0 → 1.1.0

双视图关闭录屏时，1.0.0 与 1.1.0 每秒可见画面变化分别为 23.756 和 23.733 次。开启录屏时，1.1.0 为 23.200 次。数据来自同一台电脑。

![Windows 播放实测](../benchmarks/1.1.0/dual-view.svg)

[Windows 播放实测](../benchmarks/1.1.0/README.md) · [CSV](../benchmarks/1.1.0/summary.csv) · [P95](../benchmarks/1.1.0/frame-gaps.svg)

### 历史测量

历史版本 0.1.11 RC6H2 在 Windows、RTX 3060、双路各 960 × 540、24 fps 时间轴下，首次和重复播放分别达到每秒 23.900 和 23.967 组画面变化，混合负载下降至 12.667 组。数据来自 R11 历史测量，适用于当时的测试机器与场景。

双视图首次播放的前 5 秒，关闭录屏时每秒更新 23.4 组画面，开启录屏时为 12.4 组。对一段 5 秒运镜而言，这比整段 30 秒的平均值更能反映第一遍观看的体验。

![首次播放与重复播放的前 5 秒](../benchmarks/opening-window.svg)

![录屏对首次和重复播放的影响](../benchmarks/playback.svg)

首轮双视图的画面间隔第 95 百分位为 43.3 毫秒，录屏时升至 81.2 毫秒，边渲染边播放时达到 141.7 毫秒。检查运镜节奏时，建议先关闭录屏并暂停后台渲染。

![各负载下的帧间隔](../benchmarks/frame-pacing.svg)

历史验收共 109 项，通过 70 项，进行中 27 项，待复测 6 项，失败 2 项，阻塞 4 项。大场景漫游和高延迟下的暂停对齐仍有限制。

[性能研究](../benchmarks/README.md) · [CSV](../benchmarks/playback.csv) · [已知问题](../known-issues.md)

## 参与贡献 · 安全报告

[参与贡献](../../CONTRIBUTING.md) · [安全报告](../../SECURITY.md) · [Roadmap](../roadmap.md) · [MIT](../../LICENSE) · [GPL-3.0+](../../LICENSES/GPL-3.0-or-later.txt)

独立自研的桌面端代码采用 MIT，Blender 端的 Python 组件采用 GPL-3.0-or-later。第三方组件保留各自许可。 [许可与致谢](../licensing.md)

[五羊咩咩成](https://orcid.org/0009-0007-7914-0207)独立开发，与 Blender 基金会、OpenAI 或 Anthropic 无隶属关系。
